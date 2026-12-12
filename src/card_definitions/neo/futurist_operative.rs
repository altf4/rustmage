const TAPPED: StatValue = StatValue::Not(&StatValue::SourceUntapped);

const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(1),
    toughness: Some(1),
    own_turn: false,
    condition: Some(TAPPED),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceTappedCreatureTypes(&["Human", "Citizen"]),
            StaticAbilityFragment::BaseStatSetter(0, BASE),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: TAPPED,
                keywords: Keywords::CANT_BE_BLOCKED,
            },
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(BASE),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::UntapSource],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
