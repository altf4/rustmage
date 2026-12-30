// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_for(PlayerSet::Opponent, 1),
        Instruction::SearchFor {
            player: PlayerSet::Opponent,
            required: false,
            spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
        },
    ])],
    ..CardRules::EMPTY
};
