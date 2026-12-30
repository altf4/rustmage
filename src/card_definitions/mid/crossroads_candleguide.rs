pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    ..CardRules::EMPTY
};
