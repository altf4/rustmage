pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileGraveyard(PlayerSet::Each),
            Instruction::ProhibitNoncreatureCastingThisTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),

    ..CardRules::EMPTY
};
