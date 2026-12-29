pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledUntappedCreatureKeywords {
                other: true,
                keywords: Keywords::HEXPROOF,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledTappedKeywords {
                other: true,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
    ],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | LAND_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
