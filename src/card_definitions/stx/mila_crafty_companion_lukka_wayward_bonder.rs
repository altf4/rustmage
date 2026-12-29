pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OpponentAttacksYourPlaneswalkers,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    kinds: 64,
                    ..BattlefieldFilter::YOURS
                }]),
                CounterKind::Loyalty,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControlledPermanent,
            targets: TargetPlan::NONE,
            program: &[Instruction::MayDraw { skip: 1 }, Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
