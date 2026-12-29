pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Sorcery)],
    }],
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
            Instruction::CopyNextInstantSorcery { ability: 1 },
        ]),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    ..CardRules::EMPTY
};
