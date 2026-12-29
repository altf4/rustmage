pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(2),
            Instruction::gain_life(3),
            Instruction::Skip(1),
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 3,
                colored: [0, 0, 1, 0, 0, 0],
            },
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
