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
        kicker_cost: Some(ManaCost::BLUE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
