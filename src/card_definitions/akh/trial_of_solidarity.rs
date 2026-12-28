pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::BoostControlledPermanents {
                filter: ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 2,
                    toughness: 1,
                },
                keywords: Keywords::VIGILANCE,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SubtypeAny(&[
                "Cartouche",
            ])),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        },
    ],
    ..CardRules::EMPTY
};
