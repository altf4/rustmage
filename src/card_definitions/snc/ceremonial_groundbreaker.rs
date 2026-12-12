const CREATURE: TargetRule = TargetRule::creature_you_control();
const STATS: Stats = Stats {
    power: 2,
    toughness: 1,
};

const fn equip(generic: u32, recipient: TargetRule) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            generic,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(recipient)),
        program: &[Instruction::AttachSource],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: true,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: STATS,
            keywords: Keywords::TRAMPLE,
        }),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::AttachmentStats(STATS),
        ],
    }],
    activated: &[
        equip(
            1,
            TargetRule::Filtered {
                base: &CREATURE,
                predicate: &TargetPredicate::Subtype("Citizen"),
            },
        ),
        equip(3, CREATURE),
    ],
    ..CardRules::EMPTY
};
