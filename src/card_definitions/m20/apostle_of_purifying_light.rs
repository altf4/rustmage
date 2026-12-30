pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
