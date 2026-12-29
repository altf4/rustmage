const fn untap_cost(
    number: std::num::NonZeroU16,
    white: u32,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::UntapCreatures(number),
                filter: SacrificeFilter::CREATURE,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost {
                generic: 0,
                colored: [white, 0, 0, 0, 0, 0],
            })
        },
        targets: TargetPlan::NONE,
        program,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        untap_cost(
            printed_nonzero!(1),
            1,
            &[Instruction::create_tokens(Card::from_catalogue_id(7240), 1)],
        ),
        untap_cost(printed_nonzero!(2), 2, &[Instruction::draw(1)]),
        untap_cost(printed_nonzero!(15), 5, &[Instruction::WinGame]),
    ],
    ..CardRules::EMPTY
};
