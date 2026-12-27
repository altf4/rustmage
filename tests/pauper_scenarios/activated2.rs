//! Targeted creature activations and their costs, including cases where the source has left play before resolution.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Payment {
    Tap,
    Sacrifice,
    TapSacrifice,
    ManaOnly,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Any,
    Creature,
    Flying,
    Blue,
    Combat,
    Blocking,
    Player,
    Opponent,
    PlayerOrWalker,
    OpponentOrWalker,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Recipient {
    Creature,
    Friendly,
    Large,
    Green,
    Red,
    Black,
    RedOrGreen,
    Soldier,
    Flying,
    Attacking,
    Blocking,
    Combat,
}

struct Case {
    name: &'static str,
    ability: u16,
    mana: Mana,
    payment: Payment,
    keywords: Keywords,
}
fn case(
    name: &'static str,
    ability: u16,
    mana: Mana,
    payment: Payment,
    keywords: Keywords,
) -> Case {
    Case {
        name,
        ability,
        mana,
        payment,
        keywords,
    }
}
fn block(g: &mut Game, attacker: CardId, blocker: CardId) {
    attack(g, attacker);
    advance(g, |g| g.state.pending == Pending::Blockers);
    act(g, Action::Block { attacker, blocker });
    act(g, Action::FinishBlockers);
}
fn forbid(g: &mut Game, target: Target) {
    reject(g, Action::ChooseTarget { target });
}
impl Case {
    #[track_caller]
    fn source(&self, g: &mut Game) -> CardId {
        let id = put(g, P, self.name, Zone::Battlefield);
        assert_eq!(g.keywords(id), self.keywords, "{}", self.name);
        id
    }
    #[track_caller]
    fn start(&self, g: &mut Game, id: CardId) {
        let action = activate(id, self.ability);
        if self.name == "Bloodpyre Elemental" {
            g.state.step = Step::BeginCombat;
            reject(g, action.clone());
            g.state.step = Step::Main1;
        }
        exact_cost(g, self.mana, action);
    }
    #[track_caller]
    fn finish(&self, g: &mut Game, id: CardId, target: Option<Target>) {
        if let Some(t) = target {
            choose_targets(g, &[t]);
        }
        pay(g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        match self.payment {
            Payment::Tap => assert!(g.object_view(id).tapped),
            Payment::TapSacrifice | Payment::Sacrifice => {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard)
            }
            Payment::ManaOnly => assert!(!g.object_view(id).tapped),
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        settle(g);
    }
    #[track_caller]
    fn hit(self, scope: Scope, amount: i128) {
        let mut g = scenario(P);
        let id = self.source(&mut g);
        let target = put(
            &mut g,
            Q,
            if matches!(scope, Scope::Blue | Scope::Flying) {
                "Air Elemental"
            } else {
                "Ancient Brontodon"
            },
            Zone::Battlefield,
        );
        let idle = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
        g.state.objects[walker as usize].counters.loyalty = 8;
        let attacker = put(&mut g, P, "Ancient Brontodon", Zone::Battlefield);
        let mut objects = vec![target];
        if matches!(scope, Scope::Combat | Scope::Blocking) {
            block(&mut g, attacker, target);
            if scope == Scope::Combat {
                objects.push(attacker);
            }
        }
        self.start(&mut g, id);
        if matches!(
            scope,
            Scope::Any | Scope::PlayerOrWalker | Scope::OpponentOrWalker
        ) {
            let mut child = g.clone();
            self.finish(&mut child, id, Some(Target::Card(walker)));
            assert_eq!(
                child.object_view(walker).counters.loyalty,
                8 - amount as u64
            );
        } else {
            forbid(&mut g, Target::Card(walker));
        }
        if matches!(
            scope,
            Scope::Player
                | Scope::Opponent
                | Scope::Any
                | Scope::PlayerOrWalker
                | Scope::OpponentOrWalker
        ) {
            if scope != Scope::Any {
                forbid(&mut g, Target::Card(target));
            }
            let gain = if matches!(
                self.name,
                "Blight Keeper" | "Bloodrite Invoker" | "Death Cultist"
            ) {
                amount
            } else {
                0
            };
            for player in [P, Q] {
                if player == P && matches!(scope, Scope::Opponent | Scope::OpponentOrWalker) {
                    forbid(&mut g, Target::Player(P));
                    continue;
                }
                let mut child = g.clone();
                self.finish(&mut child, id, Some(Target::Player(player)));
                assert_eq!(
                    child.state.players[0].life,
                    20 + gain - if player == P { amount } else { 0 }
                );
                assert_eq!(
                    child.state.players[1].life,
                    20 - if player == Q { amount } else { 0 }
                );
            }
            if scope != Scope::Any {
                return;
            }
        } else {
            forbid(&mut g, Target::Player(Q));
        }
        if matches!(
            scope,
            Scope::Flying | Scope::Blue | Scope::Blocking | Scope::Combat
        ) {
            forbid(&mut g, Target::Card(idle));
        }
        if scope == Scope::Blocking {
            forbid(&mut g, Target::Card(attacker));
        }
        for victim in objects {
            let mut child = g.clone();
            self.finish(&mut child, id, Some(Target::Card(victim)));
            assert_eq!(child.object_view(victim).damage, amount, "{}", self.name);
            assert_eq!(
                child.state.players[1].life,
                if self.name == "Rakdos Ickspitter" {
                    19
                } else {
                    20
                }
            );
        }
    }
    #[track_caller]
    fn resolve_untargeted(self, draws: usize, life: i128, loss: i128) {
        let mut g = scenario(P);
        let id = self.source(&mut g);
        let before = stats(&g, id);
        self.start(&mut g, id);
        self.finish(&mut g, id, None);
        assert_eq!(g.hand_count(P), draws);
        assert_eq!(g.state.players[0].life, 20 + life);
        assert_eq!(g.state.players[1].life, 20 - loss);
        if draws == 0 && life == 0 && loss == 0 {
            assert_eq!(g.object_view(id).counters.plus_one, 1);
            assert_eq!(stats(&g, id), (before.0 + 1, before.1 + 1));
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(g.object_view(id).counters.plus_one, 1);
        }
    }
    #[track_caller]
    fn turn(self, target: &str, invalid: &str, untap: bool) {
        let mut g = scenario(P);
        let id = self.source(&mut g);
        assert_eq!(
            g.object_view(id).card.is_snow(),
            self.name == "Squall Drifter"
        );
        let valid = put(&mut g, Q, target, Zone::Battlefield);
        let invalid = put(&mut g, Q, invalid, Zone::Battlefield);
        g.state.objects[valid as usize].tapped = untap;
        g.state.objects[invalid as usize].tapped = untap;
        self.start(&mut g, id);
        forbid(&mut g, Target::Card(invalid));
        self.finish(&mut g, id, Some(Target::Card(valid)));
        assert_eq!(g.object_view(valid).tapped, !untap);
        assert_eq!(g.object_view(invalid).tapped, untap);
    }
    #[track_caller]
    fn modify(self, role: Recipient, change: (i128, i128), keyword: Keywords) {
        let mut g = scenario(P);
        let id = self.source(&mut g);
        let valid = match role {
            Recipient::Friendly => put(&mut g, P, "Bear Cub", Zone::Battlefield),
            Recipient::Attacking | Recipient::Combat | Recipient::Blocking => {
                let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
                let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
                block(&mut g, attacker, blocker);
                if role == Recipient::Blocking {
                    blocker
                } else {
                    attacker
                }
            }
            Recipient::Large => put(&mut g, Q, "Craw Wurm", Zone::Battlefield),
            Recipient::Green => put(&mut g, Q, "Bear Cub", Zone::Battlefield),
            Recipient::Black => put(&mut g, Q, "Walking Corpse", Zone::Battlefield),
            Recipient::Red | Recipient::RedOrGreen => {
                put(&mut g, Q, "Hill Giant", Zone::Battlefield)
            }
            Recipient::Soldier => put(&mut g, Q, "Elite Vanguard", Zone::Battlefield),
            Recipient::Flying => put(&mut g, Q, "Air Elemental", Zone::Battlefield),
            Recipient::Creature => put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield),
        };
        let invalid = put(
            &mut g,
            Q,
            match role {
                Recipient::Creature => "Forest",
                Recipient::Green | Recipient::RedOrGreen => "Walking Corpse",
                _ => "Bear Cub",
            },
            Zone::Battlefield,
        );
        let before = stats(&g, valid);
        let original = g.keywords(valid);
        self.start(&mut g, id);
        forbid(&mut g, Target::Card(invalid));
        self.finish(&mut g, id, Some(Target::Card(valid)));
        let adjustment = match self.name {
            "Myr Scrapling" => 1,
            "Fume Spitter" => -1,
            _ => 0,
        };
        assert_eq!(
            g.object_view(valid).counters.plus_one,
            u64::from(adjustment == 1)
        );
        assert_eq!(
            g.object_view(valid).counters.minus_one,
            u64::from(adjustment == -1)
        );
        let base = (before.0 + adjustment, before.1 + adjustment);
        assert_eq!(
            stats(&g, valid),
            (base.0 + change.0, base.1 + change.1),
            "{}",
            self.name
        );
        assert_eq!(g.keywords(valid), original.union(keyword));
        assert_eq!(g.hand_count(P), usize::from(self.name == "Savage Gorilla"));
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, valid), base);
        assert_eq!(g.keywords(valid), original);
    }
}

#[track_caller]
fn restrict(name: &str, mana: Mana, power_bound: bool) {
    let mut g = scenario(P);
    let id = put(&mut g, P, name, Zone::Battlefield);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    exact_cost(&mut g, mana, activate(id, 0));
    if power_bound {
        forbid(&mut g, Target::Card(big));
    }
    let target = if name == "Jamuraan Lion" {
        blocker
    } else {
        attacker
    };
    choose_targets(&mut g, &[Target::Card(target)]);
    pay(&mut g);
    if name == "Cephalid Pathmage" {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    } else {
        assert!(g.object_view(id).tapped);
    }
    settle(&mut g);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(&mut g, Action::Block { blocker, attacker });
    assert_eq!(
        g.legal_actions().contains(&Action::Block {
            blocker: big,
            attacker
        }),
        name == "Jamuraan Lion"
    );
}

#[test]
fn damage_and_life_abilities_respect_their_target_restrictions() {
    case(
        "Vulshok Sorcerer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::HASTE,
    )
    .hit(Scope::Any, 1);
    case(
        "Acolyte of Xathrid",
        0,
        [0, 0, 1, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Player, 1);
    case(
        "Anaba Shaman",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Barbarian Lunatic",
        0,
        [0, 0, 0, 1, 0, 2],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Creature, 2);
    case(
        "Bile Urchin",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Player, 1);
    case(
        "Blight Keeper",
        0,
        [0, 0, 1, 0, 0, 7],
        Payment::TapSacrifice,
        Keywords::FLYING,
    )
    .hit(Scope::Opponent, 4);
    case(
        "Bloodpyre Elemental",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Creature, 4);
    case(
        "Bloodrite Invoker",
        0,
        [0, 0, 0, 0, 0, 8],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::Player, 3);
    case(
        "Cackling Imp",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::FLYING,
    )
    .hit(Scope::Player, 1);
    case(
        "Crackling Triton",
        0,
        [0, 0, 0, 1, 0, 2],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Any, 2);
    case(
        "Crossbow Infantry",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Combat, 1);
    case(
        "D'Avenant Archer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Combat, 1);
    case(
        "Death Cultist",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Player, 1);
    case(
        "Dive Bomber",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::TapSacrifice,
        Keywords::FLYING,
    )
    .hit(Scope::Combat, 2);
    case(
        "Expendable Troops",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Combat, 2);
    case(
        "Flamewave Invoker",
        0,
        [0, 0, 0, 1, 0, 7],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::PlayerOrWalker, 5);
    case(
        "Frostling",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Creature, 1);
    case(
        "Grapeshot Catapult",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Flying, 1);
    case(
        "Heavy Ballista",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Combat, 2);
    case(
        "Lightning-Core Excavator",
        0,
        [0, 0, 0, 0, 0, 5],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Any, 3);
    case(
        "Mogg Fanatic",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Prodigal Pyromancer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Prodigal Sorcerer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Rakdos Ickspitter",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Creature, 1);
    case(
        "Razorfin Hunter",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Rootwater Hunter",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Sarpadian Simulacrum",
        0,
        [0, 0, 0, 1, 0, 3],
        Payment::Sacrifice,
        Keywords::HASTE,
    )
    .hit(Scope::Creature, 4);
    case(
        "Scalding Devil",
        0,
        [0, 0, 0, 1, 0, 2],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::PlayerOrWalker, 1);
    case(
        "Scaldkin",
        0,
        [0, 0, 0, 1, 0, 2],
        Payment::Sacrifice,
        Keywords::FLYING,
    )
    .hit(Scope::Any, 2);
    case(
        "Shock Troops",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Any, 2);
    case(
        "Slingshot Goblin",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Blue, 2);
    case(
        "Soldier Replica",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Combat, 3);
    case(
        "Stinging Barrier",
        0,
        [0, 1, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::DEFENDER,
    )
    .hit(Scope::Any, 1);
    case(
        "Thornwind Faeries",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::FLYING,
    )
    .hit(Scope::Any, 1);
    case(
        "Valakut Invoker",
        0,
        [0, 0, 0, 0, 0, 8],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::Any, 3);
    case(
        "Viashino Fangtail",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Viridian Scout",
        0,
        [0, 0, 0, 0, 1, 2],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Flying, 2);
    case(
        "Volcanic Rambler",
        0,
        [0, 0, 0, 1, 0, 2],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::PlayerOrWalker, 1);
    case(
        "Vulshok Replica",
        0,
        [0, 0, 0, 1, 0, 1],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::PlayerOrWalker, 3);
    case(
        "War-Torch Goblin",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .hit(Scope::Blocking, 2);
    case(
        "Zealot of the God-Pharaoh",
        0,
        [0, 0, 0, 1, 0, 4],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .hit(Scope::OpponentOrWalker, 2);
    case(
        "Zuran Spellcaster",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Any, 1);
    case(
        "Stormscape Apprentice",
        1,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Player, 1);
    case(
        "Thunderscape Apprentice",
        0,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .hit(Scope::Player, 1);
}

#[test]
fn sacrifices_and_taps_are_paid_before_drawing_gaining_life_or_growing() {
    case(
        "Alchemist's Apprentice",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(1, 0, 0);
    case(
        "Ant-Man, Scott Lang",
        0,
        [0, 0, 0, 0, 0, 4],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 0);
    case(
        "Archers' Parapet",
        0,
        [0, 0, 1, 0, 0, 1],
        Payment::Tap,
        Keywords::DEFENDER,
    )
    .resolve_untargeted(0, 0, 1);
    case(
        "Bhaal's Invoker",
        0,
        [0, 0, 0, 0, 0, 8],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 4);
    case(
        "Bottle Gnomes",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 3, 0);
    case(
        "Brindle Boar",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 4, 0);
    case(
        "Carnivorous Moss-Beast",
        0,
        [0, 0, 0, 0, 2, 5],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 0);
    case(
        "Dedicated Martyr",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 3, 0);
    case(
        "Jungle Delver",
        0,
        [0, 0, 0, 0, 1, 3],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 0);
    case(
        "Moriok Replica",
        0,
        [0, 0, 1, 0, 0, 1],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(2, -2, 0);
    case(
        "Shore Keeper",
        0,
        [0, 1, 0, 0, 0, 7],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .resolve_untargeted(3, 0, 0);
    case(
        "Sledding Otter-Penguin",
        0,
        [0, 0, 0, 0, 0, 3],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 0);
    case(
        "Slinking Skirge",
        0,
        [0, 0, 0, 0, 0, 2],
        Payment::Sacrifice,
        Keywords::FLYING,
    )
    .resolve_untargeted(1, 0, 0);
    case(
        "Starlight Invoker",
        0,
        [1, 0, 0, 0, 0, 7],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 5, 0);
    case(
        "Stirge",
        0,
        [0, 0, 1, 0, 0, 1],
        Payment::Sacrifice,
        Keywords::FLYING.union(Keywords::CANT_BLOCK),
    )
    .resolve_untargeted(1, -1, 0);
    case(
        "Stone Haven Medic",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 1, 0);
    case(
        "Tymora's Invoker",
        0,
        [0, 0, 0, 0, 0, 8],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(2, 0, 0);
    case(
        "Verdant Automaton",
        0,
        [0, 0, 0, 0, 1, 3],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 0);
    case(
        "Welder Automaton",
        0,
        [0, 0, 0, 1, 0, 3],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 0, 1);
    case(
        "Zarichi Tiger",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .resolve_untargeted(0, 2, 0);
}

#[test]
fn creatures_can_tap_and_untap_only_the_specified_permanents() {
    case(
        "Arbor Elf",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Forest", "Island", true);
    case(
        "Auriok Transfixer",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Copper Myr", "Bear Cub", false);
    case(
        "Avacynian Priest",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Elite Vanguard", false);
    case(
        "Aysen Bureaucrats",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Hill Giant", false);
    case(
        "Blossom Dryad",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Island", "Bear Cub", true);
    case(
        "Dromoka Dunecaster",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Serra Angel", false);
    case(
        "Ephara's Warden",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Hill Giant", "Air Elemental", false);
    case(
        "Errant Doomsayers",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Hill Giant", false);
    case(
        "Fyndhorn Brownie",
        0,
        [0, 0, 0, 0, 1, 2],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Plains", true);
    case(
        "Greenside Watcher",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Heap Gate", "Plains", true);
    case(
        "Juniper Order Druid",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Plains", "Bear Cub", true);
    case(
        "Kitsune Diviner",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Dungeon Shade", "Bear Cub", false);
    case(
        "Kor Line-Slinger",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Hill Giant", "Air Elemental", false);
    case(
        "Ley Druid",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Mountain", "Bear Cub", true);
    case(
        "Rathi Trapper",
        0,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Plains", false);
    case(
        "Sigardian Priest",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Elite Vanguard", false);
    case(
        "Squall Drifter",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::FLYING,
    )
    .turn("Bear Cub", "Plains", false);
    case(
        "Stormscape Apprentice",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Plains", false);
    case(
        "Thornscape Apprentice",
        1,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Bear Cub", "Plains", false);
    case(
        "Voyaging Satyr",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .turn("Forest", "Bear Cub", true);
}

#[test]
fn targeted_stat_and_keyword_changes_use_effective_characteristics() {
    case(
        "Obsidian Acolyte",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::ManaOnly,
        Keywords::PROTECTION_BLACK,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::PROTECTION_BLACK);
    case(
        "Advance Scout",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::ManaOnly,
        Keywords::FIRST_STRIKE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Alabaster Mage",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Friendly, (0, 0), Keywords::LIFELINK);
    case(
        "Ana Disciple",
        0,
        [0, 1, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FLYING);
    case(
        "Ana Disciple",
        1,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-2, 0), Keywords::NONE);
    case(
        "Angelic Page",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::FLYING,
    )
    .modify(Recipient::Combat, (1, 1), Keywords::NONE);
    case(
        "Armorer Guildmage",
        0,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 0), Keywords::NONE);
    case(
        "Armorer Guildmage",
        1,
        [0, 0, 0, 0, 1, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 1), Keywords::NONE);
    case(
        "Battle Rampart",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::DEFENDER,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::HASTE);
    case(
        "Beacon Behemoth",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Large, (0, 0), Keywords::VIGILANCE);
    case(
        "Bloodthorn Taunter",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::HASTE,
    )
    .modify(Recipient::Large, (0, 0), Keywords::HASTE);
    case(
        "Cabal Trainee",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-2, 0), Keywords::NONE);
    case(
        "Caller of Gales",
        0,
        [0, 1, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FLYING);
    case(
        "Child of Thorns",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 1), Keywords::NONE);
    case(
        "Crimson Acolyte",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::ManaOnly,
        Keywords::PROTECTION_RED,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::PROTECTION_RED);
    case(
        "Crimson Mage",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Friendly, (0, 0), Keywords::HASTE);
    case(
        "Dega Disciple",
        0,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-2, 0), Keywords::NONE);
    case(
        "Dega Disciple",
        1,
        [0, 0, 0, 1, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (2, 0), Keywords::NONE);
    case(
        "Disciple of Tevesh Szat",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-1, -1), Keywords::NONE);
    case(
        "Disciple of Tevesh Szat",
        1,
        [0, 0, 2, 0, 0, 4],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-6, -6), Keywords::NONE);
    case(
        "Elvish Herder",
        0,
        [0, 0, 0, 0, 1, 0],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::TRAMPLE);
    case(
        "Enslaved Dwarf",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Black, (1, 0), Keywords::FIRST_STRIKE);
    case(
        "Fume Spitter",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::NONE);
    case(
        "Ghost Warden",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 1), Keywords::NONE);
    case(
        "Ghosts of the Damned",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-1, 0), Keywords::NONE);
    case(
        "Hoof Skulkin",
        0,
        [0, 0, 0, 0, 0, 3],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Green, (1, 1), Keywords::NONE);
    case(
        "Icatian Lieutenant",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Soldier, (1, 0), Keywords::NONE);
    case(
        "Icatian Scout",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Infantry Veteran",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Attacking, (1, 1), Keywords::NONE);
    case(
        "Ixalli's Keeper",
        0,
        [0, 0, 0, 0, 1, 7],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (5, 5), Keywords::TRAMPLE);
    case(
        "Jawbone Skulkin",
        0,
        [0, 0, 0, 0, 0, 2],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Red, (0, 0), Keywords::HASTE);
    case(
        "Kabuto Moth",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::FLYING,
    )
    .modify(Recipient::Creature, (1, 2), Keywords::NONE);
    case(
        "Kelsinko Ranger",
        0,
        [1, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Green, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Kithkin Daggerdare",
        0,
        [0, 0, 0, 0, 1, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Attacking, (2, 2), Keywords::NONE);
    case(
        "Kithkin Shielddare",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Blocking, (2, 2), Keywords::NONE);
    case(
        "Liberated Dwarf",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Green, (1, 0), Keywords::FIRST_STRIKE);
    case(
        "Mosstodon",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Large, (0, 0), Keywords::TRAMPLE);
    case(
        "Myr Scrapling",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::NONE);
    case(
        "Nantuko Disciple",
        0,
        [0, 0, 0, 0, 1, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (2, 2), Keywords::NONE);
    case(
        "Nim Replica",
        0,
        [0, 0, 1, 0, 0, 2],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-1, -1), Keywords::NONE);
    case(
        "Phyrexian Debaser",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::TapSacrifice,
        Keywords::FLYING,
    )
    .modify(Recipient::Creature, (-2, -2), Keywords::NONE);
    case(
        "Phyrexian Denouncer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-1, -1), Keywords::NONE);
    case(
        "Pseudodragon Familiar",
        0,
        [0, 1, 0, 0, 0, 2],
        Payment::ManaOnly,
        Keywords::FLYING,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FLYING);
    case(
        "Rabid Rats",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Blocking, (-1, -1), Keywords::NONE);
    case(
        "Rakeclaw Gargantuan",
        0,
        [0, 0, 0, 0, 0, 1],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Large, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Saltfield Recluse",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-2, 0), Keywords::NONE);
    case(
        "Savage Gorilla",
        0,
        [0, 1, 1, 0, 0, 0],
        Payment::TapSacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-3, -3), Keywords::NONE);
    case(
        "Shaper Guildmage",
        0,
        [1, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Shaper Guildmage",
        1,
        [0, 0, 1, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 0), Keywords::NONE);
    case(
        "Shield Mate",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Sacrifice,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 4), Keywords::NONE);
    case(
        "Skyshroud Archer",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Flying, (-1, -1), Keywords::NONE);
    case(
        "Smokespew Invoker",
        0,
        [0, 0, 1, 0, 0, 7],
        Payment::ManaOnly,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (-3, -3), Keywords::NONE);
    case(
        "Thornscape Apprentice",
        0,
        [0, 0, 0, 1, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (0, 0), Keywords::FIRST_STRIKE);
    case(
        "Thunderscape Apprentice",
        1,
        [0, 0, 0, 0, 1, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 1), Keywords::NONE);
    case(
        "Wilderness Hypnotist",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::RedOrGreen, (-2, 0), Keywords::NONE);
    case(
        "Wyluli Wolf",
        0,
        [0, 0, 0, 0, 0, 0],
        Payment::Tap,
        Keywords::NONE,
    )
    .modify(Recipient::Creature, (1, 1), Keywords::NONE);
}

#[test]
fn evasion_and_blocking_restrictions_change_legal_combat() {
    restrict("Cephalid Pathmage", [0, 0, 0, 0, 0, 0], false);
    restrict("Crafty Pathmage", [0, 0, 0, 0, 0, 0], true);
    restrict("Dwarven Nomad", [0, 0, 0, 0, 0, 0], true);
    restrict("Dwarven Warriors", [0, 0, 0, 0, 0, 0], true);
    restrict("Goblin Tunneler", [0, 0, 0, 0, 0, 0], true);
    restrict("Jamuraan Lion", [1, 0, 0, 0, 0, 0], false);
    restrict("Pathmaker Initiate", [0, 0, 0, 0, 0, 0], true);
}
