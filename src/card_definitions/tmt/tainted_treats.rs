// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(4),
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::create_tokens(Card(5246), 1),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
