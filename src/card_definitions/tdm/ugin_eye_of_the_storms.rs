// Complete Oracle and pinned XMage implementation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
const COLORED_PERMANENT: TargetSpec = TargetSpec::up_to(
    1,
    TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Colors(1 | 2 | 4 | 8 | 16),
    },
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCast,
            targets: TargetPlan::Single(COLORED_PERMANENT),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colorless,
                ordinal: None,
            },
            targets: TargetPlan::Single(COLORED_PERMANENT),
            program: &[Instruction::EXILE],
        },
    ],
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: loyalty(2),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(3), Instruction::draw(1)],
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: loyalty(0),
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 3,
            ]))],
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: loyalty(-11),
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec {
                filter: SearchFilter::AllOf(&[SearchFilter::Colorless, SearchFilter::Nonland]),
                maximum: u64::MAX,
                destination: SearchDestination::ExileFreeThisTurn,
                tapped: false,
                reveal: false,
            })],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
