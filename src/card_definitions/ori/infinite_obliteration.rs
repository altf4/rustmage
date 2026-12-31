// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::ChooseCreatureCardName,
            Instruction::ExileAnyNumberTargetNamedCards,
        ],
    ),
    ..CardRules::EMPTY
};
