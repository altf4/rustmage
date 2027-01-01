pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::PLAYER),
        &[
            Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Targeted),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
