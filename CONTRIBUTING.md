# Contributing to avalon

Bug reports and ideas are welcome in the issues. For anything bigger than a small fix, open an issue before you write
it: what goes into avalon is agreed on first.

## The terms

avalon is free software under the [GPL-3.0](LICENSE), and the same avalon is also going to be sold on Steam. For both to
be possible, code from others is taken in only with their consent. By opening a pull request with the box in it ticked,
you say that:

1. You wrote what you are adding, or have the right to give it, and nobody else (an employer, for one) has a claim to it.
2. It comes under the GPL-3.0, like the rest of avalon.
3. mandiclab may also use, change, distribute and sell it as part of avalon under other terms, on Steam and
   elsewhere, for good and without owing you anything for it.

It stays yours: you keep the copyright and may do with it whatever else you like. A pull request without the box ticked
is not taken in.

## Before you open one

```sh
npm run check
cargo test --workspace
```

Texts the user sees go in `ui/src/lib/lang`, in every language there, never straight into a screen.
