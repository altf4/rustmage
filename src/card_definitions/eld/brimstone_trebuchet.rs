pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Knight"])),
        targets: TargetPlan::NONE,
        program: &[Instruction::Untap(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
