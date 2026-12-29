pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::CreatureAbilityActivated),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
        TargetPlan::up_to(2, TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
        &[Instruction::BlinkUntilEndStep { under_owner: true }],
    )],
    ..CardRules::EMPTY
};
