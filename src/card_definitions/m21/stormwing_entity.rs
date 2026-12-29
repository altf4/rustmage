pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::PROWESS,
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 1),
            amount: SpellReductionAmount::Mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        })],
    }],
    ..CardRules::EMPTY
};
