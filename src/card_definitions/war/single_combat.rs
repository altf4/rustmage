const KINDS: u16 = 1 | PLANESWALKER_KIND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SacrificePermanentsExceptEachPlayersChoice(KINDS),
            Instruction::ProhibitSpellKindsUntilEndOfNextTurn(KINDS),
        ],
    ),
    ..CardRules::EMPTY
};
