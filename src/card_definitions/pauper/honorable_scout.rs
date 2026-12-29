pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::TargetPlayerStat {
                    group: 0,
                    value: StatValue::CountWithColors {
                        filter: CountFilter::controlled(CREATURE_KIND),
                        mask: colors::BLACK | colors::RED,
                    },
                },
                factor: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};
