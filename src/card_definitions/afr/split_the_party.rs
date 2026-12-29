pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ChooseHalfRoundedUp {
            players: PlayerSet::Controller,
            kind: EffectChoiceKind::ReturnTargetPlayersCreatures,
            filter: SacrificeFilter::CREATURE,
        }],
    ),
    ..CardRules::EMPTY
};
