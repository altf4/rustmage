// Typed implementation from the pinned Oracle and XMage sources.
const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Reveal an opponent's hand and choose a creature, enchantment, or planeswalker card to discard",
            targets: OPPONENT,
            program: &[Instruction::RevealTargetHandMayDiscard {
                kinds: 1 | 32 | 64,
                skip_if_chosen: 0,
            }],
        },
        SpellMode {
            text: "Target opponent sacrifices an enchantment",
            targets: OPPONENT,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 32,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
