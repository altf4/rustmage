// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_KIND | SORCERY_KIND,
                ))),
                minimum: 2,
                skip: 1,
            },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 3)),
        ],
    ),
    ..CardRules::EMPTY
};
