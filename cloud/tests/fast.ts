// A server on which a minute takes a second. Until it's asked something, it's 1970 there.
/** Goes behind the server's own code. */
export const FAST = `{
  const real = Date;
  let began = 0;
  const now = () => (began ||= real.now()) + (real.now() - began) * 60;
  globalThis.Date = class extends real {
    constructor(...at) { super(...(at.length ? at : [now()])); }
    static now = now;
  };
}
`;
