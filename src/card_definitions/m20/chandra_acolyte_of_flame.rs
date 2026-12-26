use rustmage_core::engine::temporary_tokens::TokenCleanup;

const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::PutPermanentCountersWithAnyColor {
                filters: &[BattlefieldFilter {
                    kinds: PLANESWALKER_KIND,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                colors: 8,
                kind: CounterKind::Loyalty,
                amount: AmountValue::Fixed(1),
            }],
        ),
        loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::CreateTokensWithPermanentKeywordsThenCleanup {
                token: Card::from_catalogue_id(10915),
                amount: AmountValue::Fixed(2),
                keywords: Keywords::HASTE,
                cleanup: TokenCleanup::NextEndStepSacrifice,
            }],
        ),
        loyalty(
            -2,
            one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 4 | 8,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            }),
            &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: true,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
