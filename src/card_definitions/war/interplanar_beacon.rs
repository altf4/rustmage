const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Planeswalker,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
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
