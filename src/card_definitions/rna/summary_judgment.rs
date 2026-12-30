pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::damage(5),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
