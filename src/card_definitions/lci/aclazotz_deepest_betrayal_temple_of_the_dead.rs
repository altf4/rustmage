const BAT: Card = Card::from_catalogue_id(5276);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::Discard {
                players: PlayerSet::Opponent,
                amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                remember: Some(DiscardResult::Count),
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::draw(1),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedKinds {
                relation: CastRelation::Opponent,
                kinds: LAND_KIND,
            },
            &[Instruction::create_tokens(BAT, 1)],
        ),
        TriggeredAbility::dies(&[Instruction::ReturnDepartedSourceTransformedTapped {
            counters: &[],
        }]),
    ],
    ..CardRules::EMPTY
};
