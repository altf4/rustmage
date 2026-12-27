pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(50)), &[Instruction::ReturnToHand]),
    ..CardRules::EMPTY
};
