const DRAW: Instruction = Instruction::draw(1);
const CHOOSE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};
const COPY: Instruction = Instruction::CreateCopyOfRememberedPermanent;
const BOUNCE: Instruction = Instruction::ReturnNonlandNontokenPermanents;

// The printed costs are one, two, and three pawprints, with a budget of five.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::no_modes("Choose no modes"),
        SpellMode::untargeted("Draw 1 card", &[DRAW]),
        SpellMode::untargeted("Draw 2 cards", &[DRAW, DRAW]),
        SpellMode::untargeted("Draw 3 cards", &[DRAW, DRAW, DRAW]),
        SpellMode::untargeted("Draw 4 cards", &[DRAW, DRAW, DRAW, DRAW]),
        SpellMode::untargeted("Draw 5 cards", &[DRAW, DRAW, DRAW, DRAW, DRAW]),
        SpellMode::untargeted("Copy one artifact or creature", &[CHOOSE, COPY]),
        SpellMode::untargeted(
            "Draw 1 card, then Copy one artifact or creature",
            &[DRAW, CHOOSE, COPY],
        ),
        SpellMode::untargeted(
            "Draw 2 cards, then Copy one artifact or creature",
            &[DRAW, DRAW, CHOOSE, COPY],
        ),
        SpellMode::untargeted(
            "Draw 3 cards, then Copy one artifact or creature",
            &[DRAW, DRAW, DRAW, CHOOSE, COPY],
        ),
        SpellMode::untargeted(
            "Copy two artifacts or creatures",
            &[CHOOSE, COPY, CHOOSE, COPY],
        ),
        SpellMode::untargeted(
            "Draw 1 card, then Copy two artifacts or creatures",
            &[DRAW, CHOOSE, COPY, CHOOSE, COPY],
        ),
        SpellMode::untargeted("Return nonland nontoken permanents to hand", &[BOUNCE]),
        SpellMode::untargeted(
            "Draw 1 card, then Return nonland nontoken permanents to hand",
            &[DRAW, BOUNCE],
        ),
        SpellMode::untargeted(
            "Draw 2 cards, then Return nonland nontoken permanents to hand",
            &[DRAW, DRAW, BOUNCE],
        ),
        SpellMode::untargeted(
            "Copy one artifact or creature, then Return nonland nontoken permanents to hand",
            &[CHOOSE, COPY, BOUNCE],
        ),
    ]),
    mode_counts: Some(&[0, 1, 2, 3, 4, 5, 1, 2, 3, 4, 2, 3, 1, 2, 3, 2]),
    ..CardRules::EMPTY
};
