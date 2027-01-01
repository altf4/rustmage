use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

#[test]
fn as_though_flash_checks_current_power_before_cast_and_does_not_grant_flash() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        extras: &CardExtras {
            self_cast_timing: Some(SelfCastTiming::ControlCreaturePowerAtLeast(4)),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SPELL)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.active = p.other();
        g.state.step = Step::Upkeep;
        put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        let source = put(&mut g, p, "Serra Angel", Zone::Hand);
        let enabler = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let hand = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
        let exile = spawn(&mut g, p, Card::HillGiant, Zone::Exile);
        g.grant_exile_play_permission_with_expiry(
            p,
            g.object_ref(exile),
            None,
            ExilePlayExpiry::WhileExiled,
        )
        .unwrap();
        for (id, action) in [
            (hand, Action::AnnounceCast { card: hand }),
            (exile, Action::AnnounceExile { card: exile }),
        ] {
            reject(&mut g, action.clone());
            let mut live = g.clone();
            live.add_counter(enabler, CounterKind::PlusOne, 1);
            reject(&mut live, Action::AnnounceCast { card: source });
            let mut stolen = live.clone();
            stolen.change_controller(stolen.object_ref(enabler), p.other());
            reject(&mut stolen, action.clone());
            act(&mut live, action);
            pay(&mut live);
            assert!(!live.keywords(id).contains(Keywords::FLASH));
            live.move_object(enabler, Zone::Graveyard);
            settle(&mut live);
            assert!(live.on_battlefield(id));
        }
    }
}

#[test]
fn chosen_x_gems_can_be_paid_only_with_the_exact_kind() {
    const GEM: CounterKind = CounterKind::Gem;
    const RULES: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            x_symbols: 1,
            entry_counter_rules: &[EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::ChosenX(GEM),
            }],
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(GEM), 1)),
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[]))
            },
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Engineered Explosives").unwrap();
    let _rules = fixture_rules::activate(&[(card, &RULES)]);
    for x in [0, 3] {
        let p = Player::P0;
        let mut g = scenario(p);
        let id = spawn(&mut g, p, card, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: id });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(id));
        assert!(!g.object_view(id).tapped);
        assert_eq!(g.counter_count(id, GEM), u64::from(x));
        g.add_counter(id, CounterKind::Storage, 1);
        let activate = |kind| Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::of(kind, 1),
        };
        reject(&mut g, activate(CounterKind::Storage));
        if x == 0 {
            reject(&mut g, activate(GEM));
            continue;
        }
        act(&mut g, activate(GEM));
        pay(&mut g);
        assert!(g.object_view(id).tapped);
        assert_eq!(g.counter_count(id, GEM), 2);
        assert_eq!(g.counter_count(id, CounterKind::Storage), 1);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21);
    }
}
