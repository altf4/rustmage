pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 6,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
        program: &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Targets,
            amount: 1,
            exceptions: CopyExceptions {
                add_card_types: CREATURE_KIND,
                add_soldier_subtype: true,
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            },
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            }],
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    ..CardRules::EMPTY
};
