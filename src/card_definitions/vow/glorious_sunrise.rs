pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Creatures you control get +1/+1 and gain trample until end of turn",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::GrowCreatures {
                        filter: CreatureFilter {
                            relation: 0,
                            other: false,
                            subtype: None,
                            keyword: Keywords::NONE,
                            attacking: false,
                            tokens: None,
                            artifact: false,
                        },
                        power: 1,
                        toughness: 1,
                    },
                    Instruction::GrantControlledCreaturesThisTurn(Keywords::TRAMPLE),
                ],
            },
            SpellMode {
                text: "Target land gains a green mana ability",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 2,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
            },
            SpellMode {
                text: "Draw a card if you control a creature with power 3 or greater",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::IfAmountAtLeast {
                        value: AmountValue::GreatestCreaturePower(CreatureFilter {
                            relation: 0,
                            other: false,
                            subtype: None,
                            keyword: Keywords::NONE,
                            attacking: false,
                            tokens: None,
                            artifact: false,
                        }),
                        minimum: 3,
                        skip: 1,
                    },
                    Instruction::Draw(PlayerSet::Controller, 1),
                ],
            },
            SpellMode {
                text: "Gain 3 life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
            },
        ])],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 3, 0,
        ]))],
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
