use rustmage_core::engine::replacements::TokenGroupView;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: Card(10087),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card(5241),
                amount: 1,
                tapped: false,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
