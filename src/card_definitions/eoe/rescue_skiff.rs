const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(5),
    toughness: Some(6),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 10,
    }),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::SourceCounterCreature {
            own_turn: false,
            kind: CounterKind::Charge,
            minimum: 10,
            form: SourceCreatureForm::ArtifactCreature,
            subtypes: &[],
            keywords: Keywords::FLYING,
        },
        StaticAbilityFragment::BaseStatSetter(BASE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(
            CREATURE_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::TappedCostCreaturePower,
            }],
        )
    }],
    ..CardRules::EMPTY
};
