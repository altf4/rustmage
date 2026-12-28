// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
