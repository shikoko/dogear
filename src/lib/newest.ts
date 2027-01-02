/** Something that's read again and again can come back in another order. Each time it's read, this gives what says whether
 *  that's still news then: false if something that was asked for later is there already. */
export function newest() {
  let asked = 0;
  let there = 0;
  return () => {
    const mine = ++asked;
    return () => {
      if (mine < there) return false;
      there = mine;
      return true;
    };
  };
}
