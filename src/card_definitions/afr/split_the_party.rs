pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ChooseHalf {
            players: PlayerSet::Controller,
            kind: EffectChoiceKind::ReturnTargetPlayersCreatures,
            filter: SacrificeFilter::CREATURE,
            round_up: true,
        }],
    ),
    ..CardRules::EMPTY
};
