# Observatory visual refresh

The desktop now uses a layered aurora and technical grid, gradient hero, spotlight metric cards, sliding navigation selection, illuminated reactor, animated metric changes, primary-button lift, and entrance transitions. All displayed values and scan progress remain actual backend data. Decorative reactor rotation is not a progress indicator.

Visual references: React Bits https://reactbits.dev/components and https://github.com/DavidHDev/react-bits — SpotlightCard, MagicBento, Aurora, StarBorder, AnimatedContent, and animated navigation patterns. Implementations in `components/Atmosphere.tsx` and `futuristic.css` are original CSS/React/Motion code, not copied React Bits components. The upstream MIT + Commons Clause license was inspected; no upstream code or additional dependency is incorporated, preserving the project's GPL licensing.

No WebGL or perpetual JavaScript render loop is used. Pointer lighting writes CSS variables without React state updates. Ambient animations use CSS transforms; hidden documents pause CSS animations. System reduced motion and ArchPulse's explicit setting disable decorative motion. Charts retain exact measurements without tweening fictitious readings. Effects use existing theme tokens and support all existing themes.

Validation: frontend production build, TypeScript, ESLint and ten frontend tests (eight existing and two motion-lifecycle checks). Native build and visual checks are recorded in the accompanying development session. The refreshed design is included in package release 0.1.0-2.

To inspect the real interface with separate settings: `python scripts/preview-redesign.py` (X11/XWayland display required). This uses the ordinary native backend and real machine telemetry, with app settings under ignored `artifacts/design-review`. It does not configure or run any maintenance automatically.

Native verification: optimized release build passed. Ten AT-SPI workflows passed against the isolated app PID; the directory-input case remains unsupported by WebKit EditableText. Visually inspected actual XWayland windows at 1320px and 800px widths. Screenshot: `images/dashboard-futuristic.png`. No production cleanup was run.
