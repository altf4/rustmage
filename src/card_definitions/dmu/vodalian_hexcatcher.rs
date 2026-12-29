pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                subtype: Some("Merfolk"),
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Merfolk"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: 1,
        }),
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 1,
            },
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
