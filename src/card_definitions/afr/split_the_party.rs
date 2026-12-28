pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::ChooseHalfRoundedUp {
            players: PlayerSet::Controller,
            kind: EffectChoiceKind::ReturnTargetPlayersCreatures,
            filter: SacrificeFilter::CREATURE,
        }],
    ),
    ..CardRules::EMPTY
};
