const ALTERNATIVE: ManaCost = ManaCost {
    generic: 2,
    colored: [0, 1, 0, 0, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 4,
            },
            Instruction::draw(3),
            Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card::from_catalogue_id(5302),
                amount: AmountValue::Fixed(2),
                tapped: false,
            },
            Instruction::ArrangeLibrary {
                player: PlayerSet::Opponent,
                operation: LibraryArrangement::Scry,
                amount: AmountValue::Fixed(2),
            },
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
