pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Planeswalker,
            ordinal: None,
        },
        &[Instruction::gain_life(1)],
    )],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::DistinctColorPair { amount: 1 },
                quality: &ManaQuality::restricted(ManaRestriction::PlaneswalkerSpell),
            })],
        ),
    ],
    ..CardRules::EMPTY
};
