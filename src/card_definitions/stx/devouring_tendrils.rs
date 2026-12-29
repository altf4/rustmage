pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::TriggerWhenTargetDiesThisTurn(0),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
