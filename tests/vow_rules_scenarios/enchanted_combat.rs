use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::EnchantedPlayerAttackerKeywords(
            Keywords::TRAMPLE,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::GrantExiled(ExileGrant {
                recipient: ExileRecipient::Player(PlayerSet::EventObjectController),
                payment: ExilePayment::AnyColor,
                ..ExileGrant::play(ExileWindow::ThisTurn)
            }),
        ],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn attach(g: &mut Game, p: Player, enchanted: Player) -> CardId {
    let id = put(g, p, "Grievous Wound", Zone::Hand);
    cast(g, id, Some(Target::Player(enchanted)));
    settle(g);
    id
}

#[test]
fn trample_depends_on_the_player_actually_attacked() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Grievous Wound").unwrap(), &AURA)]);
    let p = Player::P0;
    for enchanted in [p, p.other()] {
        let mut g = scenario(p);
        attach(&mut g, p, enchanted);
        let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let walker = put(&mut g, p.other(), "Oko, the Ringleader", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        g.begin_step(Step::BeginCombat);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Attack { card: first });
        let defender = g.object_ref(walker);
        act(
            &mut g,
            Action::AttackPlaneswalker {
                card: second,
                defender,
            },
        );
        act(&mut g, Action::FinishAttackers);
        assert_eq!(
            g.object_view(first).keywords.contains(Keywords::TRAMPLE),
            enchanted == p.other()
        );
        assert!(!g.object_view(second).keywords.contains(Keywords::TRAMPLE));
    }
}

#[test]
fn each_combat_dealer_grants_the_exact_exile_to_its_live_or_last_known_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Grievous Wound").unwrap(), &AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = attach(&mut g, p, p.other());
    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let one = put(&mut g, p.other(), "Grizzly Bears", Zone::Library);
    let two = put(&mut g, p.other(), "Grizzly Bears", Zone::Library);
    let damage = |id, combat, target| DamageEvent {
        source: g.damage_source(id),
        target: Target::Player(target),
        amount: 1,
        combat,
        preventable: true,
    };
    let events = [
        damage(first, true, p.other()),
        damage(second, true, p.other()),
        damage(first, true, p.other()),
        damage(second, false, p.other()),
        damage(second, true, p),
    ];
    g.apply_damage_batch(&events);
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
            .unwrap();
        act(&mut g, action);
    }
    assert_eq!(g.state.stack.len(), 2);
    g.change_controller(g.object_ref(second), p.other());
    g.move_object(second, Zone::Hand);
    g.move_object(aura, Zone::Graveyard);
    settle(&mut g);
    let rights = g.observe(p).exile_permissions;
    assert_eq!(rights.len(), 2);
    assert!(rights.iter().all(|r| [one, two].contains(&r.object.card)
        && r.spend_any_color
        && !r.spend_any_mana
        && !r.cast_only));
    assert_eq!(rights.iter().filter(|r| r.player == p).count(), 1);
    let ours = rights.iter().find(|r| r.player == p).unwrap().object.card;
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceExile { card: ours });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(ours));
}

#[test]
fn an_explicit_colorless_symbol_still_needs_colorless_mana() {
    // The fixture costs four by its ordinary route. Only the {2}{C} route
    // fits the three available units.
    const COLORLESS: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        extras: &CardExtras {
            cost_alternatives: &[ManaCost {
                colored: [0, 0, 0, 0, 0, 1],
                generic: 2,
            }],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grievous Wound").unwrap(), &AURA),
        (Card::from_name("Spellgyre").unwrap(), &COLORLESS),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    attach(&mut g, p, p.other());
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p.other(), "Spellgyre", Zone::Library);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(attacker),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    g.prepare_triggers();
    settle(&mut g);
    g.state.players[p.index()].mana = [3, 0, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceExile { card: spell });
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceExile { card: spell });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
