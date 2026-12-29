pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[
            Instruction::mill(PlayerSet::Targeted, 3),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
