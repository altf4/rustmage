pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeCurrentCombatant,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
