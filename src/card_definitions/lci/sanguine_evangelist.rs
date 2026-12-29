// Battle cry affects the other creatures still attacking when it resolves.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    other: true,
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                1,
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5276), 1)],
        },
    ],
    ..CardRules::EMPTY
};
