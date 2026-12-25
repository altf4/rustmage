const fn untap_cost(
    number: std::num::NonZeroU16,
    white: u32,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [white, 0, 0, 0, 0, 0],
            tap: true,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::UntapCreatures(number),
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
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
            &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(7240),
                amount: 1,
                tapped: false,
            }],
        ),
        untap_cost(
            printed_nonzero!(2),
            2,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        untap_cost(printed_nonzero!(15), 5, &[Instruction::WinGame]),
    ],
    ..CardRules::EMPTY
};
