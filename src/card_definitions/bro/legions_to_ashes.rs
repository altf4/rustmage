pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::ExileTargetAndItsControllersSameNameTokens],
    ),
    ..CardRules::EMPTY
};
