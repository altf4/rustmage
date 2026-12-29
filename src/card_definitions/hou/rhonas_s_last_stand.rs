// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(17363), 1),
            Instruction::PreventKindsUntapInPlayersNextStep {
                players: PlayerSet::Controller,
                kinds: LAND_KIND,
            },
        ],
    ),
    ..CardRules::EMPTY
};
