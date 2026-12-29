// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NonbasicLandsEnterTapped],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::NonbasicLandTypeWhileCounter {
                kind: BasicLandType::Mountain,
                counter: CounterKind::Conqueror,
            }],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(7)),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Conqueror,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
