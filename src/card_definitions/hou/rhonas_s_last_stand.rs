// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card(17363),
                amount: 1,
                tapped: false,
            },
            Instruction::PreventKindsUntapInPlayersNextStep {
                players: PlayerSet::Controller,
                kinds: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
