pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OpponentAttacksYourPlaneswalkers,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutPermanentGroupCounters {
                filters: &[BattlefieldFilter {
                    kinds: 64,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                kind: CounterKind::Loyalty,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControlledPermanent,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayDraw { skip: 1 },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
