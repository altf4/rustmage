pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::TargetPlayerExilesHandCard,
            Instruction::IfCastFromGraveyard { skip: 1 },
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
