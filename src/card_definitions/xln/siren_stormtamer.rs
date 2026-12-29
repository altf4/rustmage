pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        one(TargetRule::SpellOrAbilityTargetsYouOrControlledCreature),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
