-- A reproducible synthetic snapshot. All timestamps derive from the same sample head.
-- Use validators 0..1535 so ranking, status totals, and proposer links agree.
INSERT INTO validators (validator_index,pubkey,status,slashed,balance_gwei,effective_balance_gwei,
                        activation_epoch,exit_epoch,withdrawal_credentials)
SELECT i, '0x' || md5('pk1:' || i) || md5('pk2:' || i) || md5('pk3:' || i),
       CASE WHEN i < 1500 THEN 'active_ongoing' WHEN i < 1520 THEN 'pending_queued'
            WHEN i < 1534 THEN 'exited_unslashed' ELSE 'exited_slashed' END, i >= 1534,
       CASE WHEN i >= 1520 THEN 31000000000 WHEN i >= 1500 THEN 32000000000
            WHEN i % 97 = 0 THEN 2048000000000 ELSE 32000000000 END
            + (i * 101003711::bigint + 53182327) % 999999000,
       CASE WHEN i < 1500 AND i % 97 = 0 THEN 2048000000000 ELSE 32000000000 END,
       CASE WHEN i BETWEEN 1500 AND 1519 THEN NULL ELSE i END,
       CASE WHEN i >= 1520 THEN 383742 END,
       CASE WHEN i < 1500 AND i % 97 = 0 THEN '0x02' ELSE '0x01' END
           || repeat('0', 22) || right(md5('address' || i) || md5('account' || i),40)
FROM generate_series(0,1535) i;

WITH stake AS (
    SELECT sum(effective_balance_gwei)::bigint AS eligible FROM validators WHERE status='active_ongoing'
), points AS (
    SELECT e, eligible, 98.85 + 0.57*sin(e*0.22) + 0.24*cos(e*0.57) AS rate
    FROM generate_series(383777,384002) e CROSS JOIN stake
)
INSERT INTO epochs (epoch,start_slot,end_slot,timestamp,participation_rate,voted_gwei,eligible_gwei)
SELECT e, e*32, e*32+31, 1606824023::bigint+e::bigint*384,
       CASE WHEN e < 384002 THEN rate END, CASE WHEN e < 384002 THEN round(eligible*rate/100)::bigint END,
       CASE WHEN e < 384002 THEN eligible END
FROM points;

WITH series AS (
    SELECT s AS slot, s % 113 <> 61 AS proposed,
           max(s) FILTER (WHERE s % 113 <> 61) OVER (
               ORDER BY s ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING
           ) AS parent_slot,
           count(*) FILTER (WHERE s % 113 <> 61) OVER (ORDER BY s) AS execution_offset
    FROM generate_series(383777*32,384002*32+18) s
)
INSERT INTO blocks(slot,epoch,status,timestamp,proposer_index,block_root,parent_root,state_root,
                   attestations,execution_block_number,execution_block_hash,transactions)
SELECT slot, slot/32, CASE WHEN proposed THEN 'proposed' ELSE 'skipped' END,
       1606824023::bigint+slot::bigint*12, CASE WHEN proposed THEN (slot::bigint*283)%1500 END,
       CASE WHEN proposed THEN '0x'||md5('blk1:'||slot)||md5('blk2:'||slot) END,
       CASE WHEN proposed THEN '0x'||md5('blk1:'||coalesce(parent_slot,slot-1))||md5('blk2:'||coalesce(parent_slot,slot-1)) END,
       CASE WHEN proposed THEN '0x'||md5('state1:'||slot)||md5('state2:'||slot) END,
       CASE WHEN proposed THEN 1+slot%8 END,
       CASE WHEN proposed THEN 22000000+execution_offset END,
       CASE WHEN proposed THEN '0x'||md5('exec1:'||slot)||md5('exec2:'||slot) END,
       CASE WHEN proposed THEN 12+slot%271 END
FROM series;

UPDATE chain_state SET genesis_time=1606824023, current_slot=384002*32+18,
    finalized_epoch=384000, validator_snapshot_slot=384002*32+18,
    active_validators=(SELECT count(*) FROM validators WHERE status='active_ongoing'),
    pending_validators=(SELECT count(*) FROM validators WHERE status='pending_queued'),
    updated_at=to_timestamp(1606824023::bigint+(384002::bigint*32+18)*12)
WHERE id=1;

-- Two sample branches observed before the canonical proposal arrived.
INSERT INTO forked_blocks (slot,epoch,status,timestamp,proposer_index,block_root,parent_root,state_root,
                           attestations,execution_block_number,execution_block_hash,transactions)
SELECT slot,epoch,'proposed',timestamp,proposer_index,'0x'||md5('fork1:'||slot)||md5('fork2:'||slot),
       parent_root,'0x'||md5('forkstate1:'||slot)||md5('forkstate2:'||slot),attestations,
       execution_block_number,'0x'||md5('forkexec1:'||slot)||md5('forkexec2:'||slot),transactions+1
FROM blocks WHERE slot IN (384001*32+3,384002*32+9) AND status='proposed';
