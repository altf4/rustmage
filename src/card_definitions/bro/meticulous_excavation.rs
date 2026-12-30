pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            one(TargetRule::your_permanent(0)),
            &[
                Instruction::IfTargetHasUnearth { skip: 3 },
                Instruction::ExileTargetsRemember,
                Instruction::ReturnExiledResultToHands,
                Instruction::Skip(1),
                Instruction::RETURN_TO_HAND,
            ],
        )
    }],
    ..CardRules::EMPTY
};
