pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        &[Instruction::grow_group(BattlefieldGroup::ATTACKERS, 1, 0)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::double_stats(Subject::Source)],
    )],

    ..CardRules::EMPTY
};
