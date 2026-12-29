const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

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
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::DistinctColorPair { amount: 1 },
                quality: &ManaQuality::restricted(ManaRestriction::PlaneswalkerSpell),
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
