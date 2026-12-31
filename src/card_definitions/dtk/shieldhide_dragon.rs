pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::White, ChoiceColor::White]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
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
    ..CardRules::EMPTY
};
