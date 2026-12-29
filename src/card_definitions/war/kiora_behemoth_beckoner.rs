const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::loyalty(amount),
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::CreaturePowerAtLeast(4)),
        &[Instruction::draw(1)],
    )],
    activated: &[loyalty(
        -1,
        one(TargetRule::PERMANENT),
        &[Instruction::Untap(Subject::Targets)],
    )],
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
