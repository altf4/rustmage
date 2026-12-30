// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::kinds(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        &[Instruction::mill(PlayerSet::Controller, 2)],
    )],
    activated: &[ActivatedAbility {
        exhaust: true,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
            one(TargetRule::in_your_graveyard(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            &[
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
