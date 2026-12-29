pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileFromRevealedHandAndGraveyard { kinds: 1 | 16 }],
    ),
    ..CardRules::EMPTY
};
