pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::May { skip: 1 }, Instruction::Exile],
        },
        TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::SourceInYourGraveyard,
                    event: &TriggerCondition::Surveilled,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayControllerLifeScaled {
                    amount: AmountValue::Fixed(3),
                    skip: 1,
                },
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        },
    ],
    ..CardRules::EMPTY
};
