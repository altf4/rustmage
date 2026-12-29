pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
