const fn loyalty(n: i32, targets: TargetPlan, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(n),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::ControllerHandSize),
                    minimum: 1,
                    skip: 6,
                },
                Instruction::may(5),
                Instruction::DiscardRememberKinds(PlayerSet::Controller, 1),
                Instruction::IfDiscardedKinds {
                    kinds: CREATURE_KIND,
                    skip: 2,
                },
                Instruction::draw(2),
                Instruction::Skip(1),
                Instruction::draw(1),
            ],
        ),
        loyalty(
            -2,
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[
                Instruction::CaptureEntryResult,
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: true,
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    ability: 0,
                },
            ],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(8986))],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    ..CardRules::EMPTY
};
