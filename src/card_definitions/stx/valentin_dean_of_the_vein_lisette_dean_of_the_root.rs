pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingNontokenCreatureDeath {
            ability: 0,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
            Instruction::create_tokens(Card::from_catalogue_id(8985), 1),
        ],
    )],
    ..CardRules::EMPTY
};
