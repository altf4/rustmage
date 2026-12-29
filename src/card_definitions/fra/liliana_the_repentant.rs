// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::kinds(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Controller, 2)],
    }],
    activated: &[ActivatedAbility {
        exhaust: true,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 5,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: one(TargetRule::in_your_graveyard(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
