pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::DamagedPlayer)),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
