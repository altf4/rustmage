// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    enters: Counters {
        plus_one: 0,
        minus_one: 1,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((None, 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[
            Instruction::Counter,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
