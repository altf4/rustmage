// Storm is granted to the actual instant/sorcery spell, not an observer ability.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantInstantSorceryStorm { ability: 1 }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(5),
            )])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Reflexive),
            &[Instruction::copy_spell(
                SpellCopyCount::EarlierSpellsThisTurn,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
