use super::*;
use rustmage::PaidCastOrigin;

pub(super) fn exercise(audit: &mut Audit) {
    const VARIABLE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::up_to(2, TargetRule::Any),
            &[Instruction::damage_amount(AmountValue::ChosenX)],
        ),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Surge {
                mana: ManaCost::RED,
                x_symbols: 1,
            }],
        }],
        extras: &CardExtras {
            x_symbols: 2,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Release the Gremlins"])
        .rules("Release the Gremlins", &VARIABLE)
        .start(audit);
    let card = t.id("Release the Gremlins");
    let route = Action::AnnouncePrintedManaAlternative {
        object: t.game().object_ref(card),
        face: CastFace::Normal,
        cost: ManaCost::RED,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    t.reject(route.clone());
    t.resolve("Grizzly Bears");
    t.act(route);
    assert_eq!(t.kind(), K::X);
    assert!(t.game().observe(P1).x_choice.is_none());
    t.act(Action::ChooseX { value: 2 });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.act(Action::FinishTargets);
    t.pay();
    let item = t.game().state.stack.last().unwrap();
    assert_eq!(item.mana_value(), 5);
    assert_eq!(item.cast.unwrap().payment.iter().sum::<u32>(), 3);
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 18);
}
