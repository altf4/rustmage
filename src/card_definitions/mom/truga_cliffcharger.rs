pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[SearchFilter::Land, SearchFilter::Kinds(BATTLE_KIND)]),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
