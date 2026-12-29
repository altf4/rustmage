pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[
            Instruction::DESTROY,
            Instruction::IfKicked { skip: 1 },
            Instruction::scry(2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
