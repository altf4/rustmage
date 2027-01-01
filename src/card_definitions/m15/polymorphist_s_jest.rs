pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ChangePlayerCreatureForm {
            players: PlayerSet::Targeted,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Frog"]),
                base: Some((1, 1)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: Some(colors::BLUE),
            remove_abilities: true,
        }],
    ),
    ..CardRules::EMPTY
};
