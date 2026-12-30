pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: CREATURE_KIND,
        }),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
