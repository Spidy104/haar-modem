# haar-modem

**Your photos called. The line was terrible. They got through anyway.**

This is a whole radio link for pictures, in software. It squashes a photo, chops it into packets, throws them through simulated static, then digs them back out. Written from scratch in Rust with zero dependencies, because `cargo add modem` felt like cheating.

The blurry version goes first and the detail follows. So when the channel gets ugly, you get a slightly soft cat instead of no cat.

## Try it

You need Rust 1.101 or newer. No downloads required for this one:

```
cargo run --release -- send clouds 2
```

Now with your own photo and a nastier channel:

```
cargo run --release -- send cat.png 0
```

The number is the signal-to-noise ratio in dB. At 10, life is good. At 0, the noise is as loud as you are. Open `data/out.png` to see the original, the rebuilt picture and the same photo sent as raw pixels, side by side. That last one is why modems exist.

It reads 8-bit RGB PNG, gray TIFF and PGM, and everything comes out gray. It's not a bug, it's film noir.

## Three commands. That's the menu.

| Command | What it does |
|---|---|
| `fetch <set>` | Downloads test photos and checks every byte |
| `send <image> <dB>` | Sends a picture through the static. Skip the dB to see only the compression |
| `check` | Tries very hard to break everything, then times it |

Plain `fetch` shows the photo sets and their terms. `send <set>` needs them on disk, and `check` does more with them. They belong to other people, so none are in this repo.

## What's under the hood

```
photo -> wavelet -> quantizer -> entropy coder -> packets -> polar code -> radio wave
                                                                             |
                                                                       static, fading
                                                                             |
photo <- wavelet <- patch holes <- decoder <- checksum <- 8 best guesses <- find packets
```

- **A wavelet codec.** Every packet decodes alone, so losing one never ruins its neighbours.
- **Polar codes with a list decoder.** It keeps eight theories about what you said and lets the checksum pick the culprit.
- **A receiver that gets no hints.** It works out when each packet starts, how strong it is and which way it's rotated.
- **A planner.** It reads the photo and the noise level, then decides what to squash, what to armour and what to say twice.
- **AVX-512, politely.** There's `unsafe`, and every block explains itself. CPUs without it get a slower path with the same answers.

Yes, it's called haar-modem. No, it doesn't use Haar wavelets any more. They were replaced by better ones, but the name had already moved in.

## Is it any good?

On photos it had never seen, its files were about 43% smaller than JPEG's at equal quality (PSNR), and about level with JPEG 2000's before packet overhead.

The big idea was to protect the blurry preview harder than the detail. It helps when the signal fades in and out. In steady static it does roughly nothing. We checked. A lot.

**Protecting the preview more gains about 0.3 to 0.5 dB under simulated fading on 65 photos it wasn't tuned on, and almost nothing in steady noise.**

The receiver finds every packet by itself in that test. It used to be told where they were, until a sharp-eyed reviewer called it out. Fair. The result survived.

## Fine print

- It's a simulation. No antennas were harmed, or used.
- It doesn't handle frequency drift, which a real radio would insist on.
- Built and tested on 64-bit Windows. `fetch` calls the `curl.exe` that ships with Windows.
- [MIT licensed](LICENSE). Take it, break it, send your cat through it.

Be kind to your packets. They've been through a lot.
