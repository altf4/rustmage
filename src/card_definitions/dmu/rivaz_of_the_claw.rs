const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const GRAVEYARD: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
        spells: CastFilter::CreatureSubtype("Dragon"),
        maximum_mana_value: None,
        lands: false,
        granted_trigger: None,
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellSubtype("Dragon")),
        })],
        ..ABILITY
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromOwnGraveyard(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreatureSubtype("Dragon"),
                ordinal: None,
            }),
            &[Instruction::GrantCastSpellTrigger(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Only,
            }],
        ),
    ],
    static_groups: GRAVEYARD,
    ..CardRules::EMPTY
};
