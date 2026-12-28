pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::TargetPlayerStat {
                    group: 0,
                    value: StatValue::CountWithColors {
                        filter: CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 1,
                            exclude: 0,
                            subtype: None,
                            other: false,
                            basic: false,
                            cards_only: false,
                        },
                        mask: 4 | 8,
                    },
                },
                factor: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};
