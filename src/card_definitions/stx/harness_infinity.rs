pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExchangeHandAndGraveyard,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
