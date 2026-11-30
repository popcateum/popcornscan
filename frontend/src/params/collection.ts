export function match(value: string): value is 'blocks' | 'epochs' | 'validators' | 'leaderboard' {
  return ['blocks', 'epochs', 'validators', 'leaderboard'].includes(value);
}
