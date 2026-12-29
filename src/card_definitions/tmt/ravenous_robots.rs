pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5277), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
        },
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURE_TOKENS,
            Keywords::HASTE,
        )],
    )],
    ..CardRules::EMPTY
};
