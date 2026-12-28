const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
    CountFilter {
        zone: CountZone::Exile,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
]);
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(2),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            ))],
        ),
        loyalty(
            -3,
            one(TargetRule::Creature),
            &[Instruction::DamageScaled(AmountValue::Stat(SPELLS_OWNED))],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(11681))],
        ),
    ],
    ..CardRules::EMPTY
};
