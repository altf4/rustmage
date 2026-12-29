pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility::ward::<2>()],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::BottomLibrary],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
