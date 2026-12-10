const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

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
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: 31,
                amount: 2,
            },
            quality: &ManaQuality {
                restriction: ManaRestriction::CreatureSpellSubtype("Dragon"),
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..ABILITY
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CastFromOwnGraveyard(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreatureSubtype("Dragon"),
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCastSpellTrigger(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDepartedSource],
        },
    ],
    static_groups: GRAVEYARD,
    extras: &CardExtras {
        static_ability_groups: GRAVEYARD,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
