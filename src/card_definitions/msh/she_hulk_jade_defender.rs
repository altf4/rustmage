// Complete printed Power-up behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2])),
        TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[
            Instruction::DESTROY,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
