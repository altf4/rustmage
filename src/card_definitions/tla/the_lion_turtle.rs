pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: true,
                block: true,
                unless: Some(StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Lesson"),
                        ..CountFilter::in_your_graveyard(0)
                    }),
                    3,
                )),
            },
        )],
    }],
    ..CardRules::EMPTY
};
