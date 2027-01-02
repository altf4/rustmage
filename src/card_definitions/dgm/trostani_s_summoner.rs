use rustmage_core::engine::replacements::TokenGroupView;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokenBatch(
        &[
            TokenGroupView {
                token: Card(16001),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card(11421),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card(20089),
                amount: 1,
                tapped: false,
            },
        ],
    )])],
    ..CardRules::EMPTY
};
