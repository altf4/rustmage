const fn search(maximum: u64) -> Instruction {
    Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, maximum))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            search(2),
            Instruction::Skip(1),
            search(1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
