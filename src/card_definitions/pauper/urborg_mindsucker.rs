pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::BLACK).with_self_sacrifice(),
            one(TargetRule::OPPONENT),
            &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
        )
    }],
    ..CardRules::EMPTY
};
