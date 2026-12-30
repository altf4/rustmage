pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::discard(2),
            Instruction::IfKicked { skip: 1 },
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        kicked_targets: Some(one(TargetRule::PLAYER)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
