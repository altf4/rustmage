pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5412), 2)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 2, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                    predicate: &TargetPredicate::Subtype("Wolf"),
                },
                TargetRule::Filtered {
                    base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                    predicate: &TargetPredicate::Subtype("Werewolf"),
                },
            ])),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        program: &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
