// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::SosFractalToken,
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Fractal"),
                    ..BattlefieldFilter::YOURS
                }]),
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                    remember: false,
                },
            ),
        ],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/jadzi_steward_of_fate_oracle_s_gift"),
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
