// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Each opponent sacrifices an artifact of their choice.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::ARTIFACT,
                amount: 1,
                optional_skip: None,
            }],
        },
        SpellMode {
            text: "Each opponent sacrifices an enchantment of their choice.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 32,
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            }],
        },
        SpellMode {
            text: "Each opponent sacrifices a creature with flying of their choice.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    keywords: Keywords::FLYING,
                    ..SacrificeFilter::CREATURE
                },
                amount: 1,
                optional_skip: None,
            }],
        },
    ]),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
