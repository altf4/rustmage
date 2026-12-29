pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledKeywordCreatureBecomesBlocked(Keywords::MENACE),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeBlockingEventAttacker,
            players: PlayerSet::EventPlayer,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                keyword: Keywords::MENACE,
                ..CreatureFilter::YOURS
            }]),
            1,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
