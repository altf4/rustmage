// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
