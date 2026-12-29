const RECONFIGURE: [ActivatedAbility; 2] = ActivatedAbility::reconfigure(generic(2));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[
                Instruction::exile_checking_type(PERMANENT_KINDS),
                Instruction::if_any_counted(1),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        ),
        RECONFIGURE[0],
        RECONFIGURE[1],
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::SourceCounters(CounterKind::PlusOne),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
