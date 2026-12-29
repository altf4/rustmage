pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: true,
                block: true,
                unless: Some(StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Lesson"),
                        ..CountFilter::in_your_graveyard(0)
                    }),
                    minimum: Some(3),
                    maximum: None,
                }),
            },
        )],
    }],
    ..CardRules::EMPTY
};
