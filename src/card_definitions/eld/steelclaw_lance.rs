const CREATURE: TargetRule = TargetRule::creature_you_control();
const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 2,
    },
    keywords: Keywords::NONE,
};

const fn equip(generic: u32, target: TargetRule) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(target),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        equipment: Some(BONUS),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS.stats)],
    }],
    activated: &[
        equip(
            1,
            TargetRule::Filtered {
                base: &CREATURE,
                predicate: &TargetPredicate::Subtype("Knight"),
            },
        ),
        equip(3, CREATURE),
    ],
    ..CardRules::EMPTY
};
