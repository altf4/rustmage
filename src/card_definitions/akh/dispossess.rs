// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseArtifactCardName,
            Instruction::ExileAnyNumberTargetNamedCards,
        ],
    ),
    ..CardRules::EMPTY
};
