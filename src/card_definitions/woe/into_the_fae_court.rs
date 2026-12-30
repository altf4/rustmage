// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::create_tokens(Card(5546), 1),
        ],
    ),
    ..CardRules::EMPTY
};
