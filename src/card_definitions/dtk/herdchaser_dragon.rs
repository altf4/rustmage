pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::OTHER_YOURS.with_subtype("Dragon")]),
            BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
        )],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Green, ChoiceColor::Green]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
