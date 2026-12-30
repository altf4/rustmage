pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnDistinctManaValuesToHand,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Stack,
                position: LibraryPosition::Bottom,
            },
        ],
    ),
    ..CardRules::EMPTY
};
