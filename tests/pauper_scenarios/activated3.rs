//! Each additional cost is selected through the normal announcement flow before the effect resolves.
use crate::flows::{TREASURE, apply_raw_and_index, attack, choose_targets};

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
enum Item {
    Creature,
    Another,
    Land,
    Artifact,
    CreatureOrArtifact,
    Token,
    Goblin,
    Elemental,
    Food,
    Discard,
    DiscardCreature,
    DiscardLand,
    DiscardArtifact,
    ExileElf,
    ExileCreature,
    Tap,
}
impl Item {
    fn add(self, g: &mut Game, owner: Player) -> CardId {
        use Item::*;
        let (name, zone) = match self {
            Creature | Another | Tap => ("Bear Cub", Zone::Battlefield),
            Artifact | CreatureOrArtifact => ("Short Bow", Zone::Battlefield),
            Land => ("Forest", Zone::Battlefield),
            Token => return spawn(g, owner, TREASURE, Zone::Battlefield),
            Goblin => ("Goblin Piker", Zone::Battlefield),
            Elemental => ("Air Elemental", Zone::Battlefield),
            Food => ("Gingerbrute", Zone::Battlefield),
            Discard | DiscardCreature => ("Bear Cub", Zone::Hand),
            DiscardArtifact => ("Short Bow", Zone::Hand),
            DiscardLand => ("Forest", Zone::Hand),
            ExileElf => ("Llanowar Elves", Zone::Graveyard),
            ExileCreature => ("Bear Cub", Zone::Graveyard),
        };
        put(g, owner, name, zone)
    }
}

fn choose_cost(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn finish(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 1);
}
struct Trial {
    g: Game,
    name: &'static str,
    source: CardId,
    recipient: CardId,
    payment: Mana,
    item: Item,
}
#[track_caller]
fn exercise(name: &'static str, item: Item, payment: Mana, keywords: Keywords) -> Trial {
    let mut g = scenario(P);
    let source = put(&mut g, P, name, Zone::Battlefield);
    assert_eq!(g.keywords(source), keywords, "{name}");
    assert_eq!(
        g.object_view(source).card.is_snow(),
        name == "Gutless Ghoul"
    );
    let recipient = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    Trial {
        g,
        name,
        source,
        recipient,
        payment,
        item,
    }
}
impl Trial {
    #[track_caller]
    fn resolve(&mut self, target: Option<Target>) {
        let g = &mut self.g;
        let other = self.item.add(g, Q);
        let material = self.item.add(g, P);
        let action = activate(self.source, 0);
        g.state.players[0].mana = self.payment;
        if matches!(
            self.name,
            "Defiant Salvager" | "Mushroom Watchdogs" | "Voracious Null"
        ) {
            g.state.step = Step::BeginCombat;
            reject(g, action.clone());
            g.state.step = Step::Main1;
        }
        let invalid = match self.item {
            Item::DiscardArtifact | Item::DiscardCreature | Item::DiscardLand => {
                Some(put(g, P, "Opt", Zone::Hand))
            }
            Item::ExileElf | Item::ExileCreature => Some(put(g, P, "Opt", Zone::Graveyard)),
            Item::Another => Some(self.source),
            Item::Discard => None,
            Item::Land => Some(put(g, P, "Bear Cub", Zone::Battlefield)),
            _ => Some(put(g, P, "Omen of the Sea", Zone::Battlefield)),
        };
        apply_raw_and_index(g, action.clone());
        if let Some(t) = target {
            choose_targets(g, &[t]);
        }
        for bad in [Some(other), invalid].into_iter().flatten() {
            let object = g.object_ref(bad);
            reject(g, Action::ChooseAdditionalCost { object });
        }
        choose_cost(g, material);
        finish(g);
        match self.item {
            Item::Tap => assert!(g.object_view(material).tapped),
            Item::ExileElf | Item::ExileCreature => {
                assert_eq!(g.object_view(material).zone, Zone::Exile)
            }
            Item::Token => assert!(!g.on_battlefield(material)),
            _ => assert_eq!(g.object_view(material).zone, Zone::Graveyard),
        }
        if matches!(
            self.name,
            "Balloon Peddler"
                | "Deepwood Drummer"
                | "Flowstone Channeler"
                | "Plague Witch"
                | "Ridged Kusite"
                | "Embraal Gear-Smasher"
                | "Kris Mage"
                | "Orcish Bloodpainter"
                | "Rummaging Goblin"
                | "Skirsdag Supplicant"
                | "Vermin Gorger"
                | "Stern Constable"
        ) {
            assert!(g.object_view(self.source).tapped);
        }
        if self.name == "Insolent Neonate" {
            assert_eq!(g.object_view(self.source).zone, Zone::Graveyard);
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        settle(g);
        if matches!(
            self.name,
            "Dai Li Censor" | "Fault Riders" | "Akki Avalanchers"
        ) {
            self.item.add(g, P);
            g.state.players[0].mana = self.payment;
            reject(g, action);
        }
    }
    #[track_caller]
    fn modify(mut self, targeted: bool, change: (i128, i128), grant: Keywords, counters: u64) {
        let target = if targeted {
            self.recipient
        } else {
            self.source
        };
        let base = stats(&self.g, target);
        let original = self.g.keywords(target);
        self.resolve(targeted.then_some(Target::Card(target)));
        let g = &mut self.g;
        let permanent = (base.0 + i128::from(counters), base.1 + i128::from(counters));
        assert_eq!(g.object_view(target).counters.plus_one, counters);
        assert_eq!(
            stats(g, target),
            (permanent.0 + change.0, permanent.1 + change.1),
            "{}",
            self.name
        );
        assert_eq!(g.keywords(target), original.union(grant));
        if self.name == "Stern Constable" {
            assert!(g.object_view(target).tapped);
        }
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(g, target), permanent);
        assert_eq!(g.keywords(target), original);
    }
    #[track_caller]
    fn resources(mut self, targeted: bool, gain: i128, loss: i128, draws: usize) {
        self.resolve(targeted.then_some(Target::Player(Q)));
        assert_eq!(self.g.state.players[0].life, 20 + gain);
        assert_eq!(self.g.state.players[1].life, 20 - loss);
        assert_eq!(self.g.hand_count(P), draws);
    }
    #[track_caller]
    fn bounce(mut self) {
        self.resolve(None);
        assert_eq!(self.g.object_view(self.source).zone, Zone::Hand);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cost {
    Mana,
    Tap,
    Sacrifice,
    TapSacrifice,
    TapDiscard,
    TapOffer,
    Offer,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Land,
    Wall,
    Either,
    ArtifactCreature,
    Kavu,
    Enchantment,
    Flying,
    Artifact,
    Defender,
    Aura,
    NoncreatureArtifact,
    FriendlyOther,
    Friendly,
    Red,
    Black,
    Attacker,
    Creature,
    FriendlyKinds,
    FriendlyPermanent,
}

#[track_caller]
fn move_target(
    g: &mut Game,
    source: CardId,
    target: CardId,
    invalid: CardId,
    mana: Mana,
    cost: Cost,
) {
    let material = match cost {
        Cost::TapDiscard => Some(put(g, P, "Opt", Zone::Hand)),
        Cost::TapOffer | Cost::Offer => Some(put(g, P, "Bear Cub", Zone::Battlefield)),
        _ => None,
    };
    g.state.players[0].mana = mana;
    apply_raw_and_index(g, activate(source, 0));
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(invalid),
        },
    );
    choose_targets(g, &[Target::Card(target)]);
    if let Some(id) = material {
        choose_cost(g, id);
    }
    finish(g);
    if let Some(id) = material {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    if matches!(cost, Cost::Sacrifice | Cost::TapSacrifice) {
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    }
    if matches!(cost, Cost::Tap | Cost::TapDiscard | Cost::TapOffer) {
        assert!(g.object_view(source).tapped);
    }
    settle(g);
}
#[track_caller]
fn remove(name: &str, mana: Mana, cost: Cost, kw: Keywords, kind: Kind, destination: Zone) {
    use Kind::*;
    let targets: &[&str] = match kind {
        Land => &["Plains"],
        Wall | Defender => &["Wall of Wood"],
        Either => &["Short Bow", "Glorious Anthem"],
        ArtifactCreature => &["Copper Myr"],
        Kavu => &["Kavu Climber"],
        Enchantment => &["Glorious Anthem"],
        Flying => &["Serra Angel"],
        Artifact => &["Copper Myr", "Short Bow"],
        Aura => &["Pacifism"],
        NoncreatureArtifact => &["Short Bow"],
        FriendlyOther | Friendly | Creature | Attacker => &["Bear Cub"],
        Red => &["Hill Giant"],
        Black => &["Walking Corpse"],
        FriendlyKinds => &["Short Bow", "Bear Cub", "Forest"],
        FriendlyPermanent => &["Forest", "Bear Cub"],
    };
    for &victim in targets {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(source), kw);
        let ours = matches!(
            kind,
            FriendlyOther | Friendly | FriendlyKinds | FriendlyPermanent | Attacker
        );
        let target = put(&mut g, if ours { P } else { Q }, victim, Zone::Battlefield);
        let invalid = match kind {
            NoncreatureArtifact => put(&mut g, Q, "Copper Myr", Zone::Battlefield),
            ArtifactCreature => put(&mut g, Q, "Short Bow", Zone::Battlefield),
            Creature => put(&mut g, Q, "Plains", Zone::Battlefield),
            FriendlyOther => source,
            Friendly | FriendlyKinds | FriendlyPermanent => {
                put(&mut g, Q, victim, Zone::Battlefield)
            }
            _ => put(&mut g, Q, "Bear Cub", Zone::Battlefield),
        };
        if kind == Aura {
            g.state.objects[target as usize].attached_to = Some(g.object_ref(invalid));
        }
        if kind == Attacker {
            attack(&mut g, target);
        }
        if name == "Westfold Rider" {
            g.state.step = Step::BeginCombat;
            reject(&mut g, activate(source, 0));
            g.state.step = Step::Main1;
        }
        move_target(&mut g, source, target, invalid, mana, cost);
        assert_eq!(g.object_view(target).zone, destination, "{name}");
        if name == "Grotag Siege-Runner" {
            assert_eq!(g.state.players[1].life, 18);
        }
    }
}
#[track_caller]
fn recover(name: &str, mana: Mana, cost: Cost, card: &str, wrong: &str) {
    let mut g = scenario(P);
    let source = put(&mut g, P, name, Zone::Battlefield);
    let valid = put(&mut g, P, card, Zone::Graveyard);
    let enemy = put(&mut g, Q, card, Zone::Graveyard);
    let exile = name == "Crypt Creeper";
    let invalid = put(
        &mut g,
        P,
        wrong,
        if exile {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        },
    );
    if !exile {
        let mut child = g.clone();
        move_target(&mut child, source, valid, enemy, mana, cost);
        assert_eq!(child.object_view(valid).zone, Zone::Hand);
    }
    move_target(
        &mut g,
        source,
        if exile { enemy } else { valid },
        invalid,
        mana,
        cost,
    );
    assert_eq!(
        g.object_view(valid).zone,
        if exile { Zone::Graveyard } else { Zone::Hand }
    );
    assert_eq!(
        g.object_view(enemy).zone,
        if exile { Zone::Exile } else { Zone::Graveyard }
    );
}

#[test]
fn paying_an_additional_cost_changes_only_the_intended_creature() {
    exercise(
        "Bloodthrone Vampire",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Carrion Feeder",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::CANT_BLOCK,
    )
    .modify(false, (0, 0), Keywords::NONE, 1);
    exercise(
        "Tireless Tribe",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 4), Keywords::NONE, 0);
    exercise(
        "Agent of Shauku",
        Item::Land,
        [0, 0, 1, 0, 0, 1],
        Keywords::NONE,
    )
    .modify(true, (2, 0), Keywords::NONE, 0);
    exercise(
        "Akki Avalanchers",
        Item::Land,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 0), Keywords::NONE, 0);
    exercise(
        "Aven Trooper",
        Item::Discard,
        [1, 0, 0, 0, 0, 2],
        Keywords::FLYING,
    )
    .modify(false, (1, 2), Keywords::NONE, 0);
    exercise(
        "Balloon Peddler",
        Item::Discard,
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(true, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Blood Bairn",
        Item::Another,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Bloodflow Connoisseur",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::NONE, 1);
    exercise(
        "Coastal Hornclaw",
        Item::Land,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Corpse Blockade",
        Item::Another,
        [0, 0, 0, 0, 0, 0],
        Keywords::DEFENDER,
    )
    .modify(false, (0, 0), Keywords::DEATHTOUCH, 0);
    exercise(
        "Dai Li Censor",
        Item::Another,
        [0, 0, 0, 0, 0, 1],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Deepwood Drummer",
        Item::Discard,
        [0, 0, 0, 0, 1, 0],
        Keywords::NONE,
    )
    .modify(true, (2, 2), Keywords::NONE, 0);
    exercise(
        "Defiant Salvager",
        Item::CreatureOrArtifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::NONE, 1);
    exercise(
        "Devouring Swarm",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::FLYING,
    )
    .modify(false, (1, 1), Keywords::NONE, 0);
    exercise(
        "Dross Hopper",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Facevaulter",
        Item::Goblin,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Fault Riders",
        Item::Land,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 0), Keywords::FIRST_STRIKE, 0);
    exercise(
        "Ferrovore",
        Item::Artifact,
        [0, 0, 0, 1, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (3, 0), Keywords::NONE, 0);
    exercise(
        "Fledgling Imp",
        Item::Discard,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Fleshgrafter",
        Item::DiscardArtifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Flowstone Channeler",
        Item::Discard,
        [0, 0, 0, 1, 0, 1],
        Keywords::NONE,
    )
    .modify(true, (1, -1), Keywords::HASTE, 0);
    exercise(
        "Glimmer Bairn",
        Item::Token,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Gnathosaur",
        Item::Artifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::TRAMPLE, 0);
    exercise(
        "Goblin Sledder",
        Item::Goblin,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(true, (1, 1), Keywords::NONE, 0);
    exercise(
        "Krark-Clan Grunt",
        Item::Artifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (1, 0), Keywords::FIRST_STRIKE, 0);
    exercise(
        "Krosan Archer",
        Item::Discard,
        [0, 0, 0, 0, 1, 0],
        Keywords::REACH,
    )
    .modify(false, (0, 2), Keywords::NONE, 0);
    exercise(
        "Mogg Raider",
        Item::Goblin,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(true, (1, 1), Keywords::NONE, 0);
    exercise(
        "Mothdust Changeling",
        Item::Tap,
        [0, 0, 0, 0, 0, 0],
        Keywords::CHANGELING,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Mushroom Watchdogs",
        Item::Food,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::VIGILANCE, 1);
    exercise(
        "Nantuko Husk",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Olivia's Dragoon",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Oxidda Daredevil",
        Item::Artifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::HASTE, 0);
    exercise(
        "Patrol Hound",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FIRST_STRIKE, 0);
    exercise(
        "Phyrexian Broodlings",
        Item::Creature,
        [0, 0, 0, 0, 0, 1],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::NONE, 1);
    exercise(
        "Phyrexian Ghoul",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Plague Witch",
        Item::Discard,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(true, (-1, -1), Keywords::NONE, 0);
    exercise(
        "Plagued Rusalka",
        Item::Creature,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(true, (-1, -1), Keywords::NONE, 0);
    exercise(
        "Ridged Kusite",
        Item::Discard,
        [0, 0, 1, 0, 0, 1],
        Keywords::NONE,
    )
    .modify(true, (1, 0), Keywords::FIRST_STRIKE, 0);
    exercise(
        "Scarred Vinebreeder",
        Item::ExileElf,
        [0, 0, 1, 0, 0, 2],
        Keywords::NONE,
    )
    .modify(false, (3, 3), Keywords::NONE, 0);
    exercise(
        "Seething Pathblazer",
        Item::Elemental,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 0), Keywords::FIRST_STRIKE, 0);
    exercise(
        "Simian Brawler",
        Item::DiscardLand,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (1, 1), Keywords::NONE, 0);
    exercise(
        "Songbird, Sonic Screamer",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::LIFELINK,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise("Telethopter", Item::Tap, [0, 0, 0, 0, 0, 0], Keywords::NONE).modify(
        false,
        (0, 0),
        Keywords::FLYING,
        0,
    );
    exercise(
        "Thermal Navigator",
        Item::Artifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::FLYING, 0);
    exercise(
        "Trenching Steed",
        Item::Land,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (0, 3), Keywords::NONE, 0);
    exercise(
        "Vampire Aristocrat",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Vampire Hounds",
        Item::DiscardCreature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .modify(false, (2, 2), Keywords::NONE, 0);
    exercise(
        "Voracious Null",
        Item::Another,
        [0, 0, 1, 0, 0, 1],
        Keywords::NONE,
    )
    .modify(false, (0, 0), Keywords::NONE, 2);
    exercise("Stern Constable", Item::Discard, [0; 6], Keywords::NONE).modify(
        true,
        (0, 0),
        Keywords::NONE,
        0,
    );
}

#[test]
fn sacrifices_and_discards_can_fund_damage_life_and_draw_abilities() {
    exercise(
        "Cephalid Scout",
        Item::Land,
        [0, 1, 0, 0, 0, 2],
        Keywords::FLYING,
    )
    .resources(false, 0, 0, 1);
    exercise(
        "Embraal Gear-Smasher",
        Item::Artifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(false, 0, 2, 0);
    exercise(
        "Gnawing Zombie",
        Item::Creature,
        [0, 0, 1, 0, 0, 1],
        Keywords::NONE,
    )
    .resources(true, 1, 1, 0);
    exercise(
        "Golgari Rotwurm",
        Item::Creature,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(true, 0, 1, 0);
    exercise(
        "Gutless Ghoul",
        Item::Creature,
        [0, 0, 0, 0, 0, 1],
        Keywords::NONE,
    )
    .resources(false, 2, 0, 0);
    exercise(
        "Insolent Neonate",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::MENACE,
    )
    .resources(false, 0, 0, 1);
    exercise(
        "Kris Mage",
        Item::Discard,
        [0, 0, 0, 1, 0, 0],
        Keywords::NONE,
    )
    .resources(true, 0, 1, 0);
    exercise(
        "Orcish Bloodpainter",
        Item::Creature,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(true, 0, 1, 0);
    exercise(
        "Rummaging Goblin",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(false, 0, 0, 1);
    exercise(
        "Scorched Rusalka",
        Item::Creature,
        [0, 0, 0, 1, 0, 0],
        Keywords::NONE,
    )
    .resources(true, 0, 1, 0);
    exercise(
        "Skirsdag Supplicant",
        Item::Discard,
        [0, 0, 1, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(false, -2, 2, 0);
    exercise(
        "Soul Shepherd",
        Item::ExileCreature,
        [1, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(false, 1, 0, 0);
    exercise(
        "Vermin Gorger",
        Item::Another,
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
    )
    .resources(false, 2, 2, 0);
}

#[test]
fn returning_a_creature_to_hand_requires_the_correct_resource() {
    exercise(
        "Escape Artist",
        Item::Discard,
        [0, 1, 0, 0, 0, 0],
        Keywords::CANT_BE_BLOCKED,
    )
    .bounce();
    exercise(
        "Neurok Prodigy",
        Item::DiscardArtifact,
        [0, 0, 0, 0, 0, 0],
        Keywords::FLYING,
    )
    .bounce();
    exercise(
        "Skywing Aven",
        Item::Discard,
        [0, 0, 0, 0, 0, 0],
        Keywords::FLYING,
    )
    .bounce();
    exercise(
        "Stormwatch Eagle",
        Item::Land,
        [0, 0, 0, 0, 0, 0],
        Keywords::FLYING,
    )
    .bounce();
}

#[test]
fn activated_removal_checks_the_exact_permanent_before_resolving() {
    remove(
        "Aegis Automaton",
        [1, 0, 0, 0, 0, 4],
        Cost::Mana,
        Keywords::NONE,
        Kind::FriendlyOther,
        Zone::Hand,
    );
    remove(
        "Barbarian Riftcutter",
        [0, 0, 0, 1, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Land,
        Zone::Graveyard,
    );
    remove(
        "Blaster Mage",
        [0, 0, 0, 1, 0, 0],
        Cost::TapDiscard,
        Keywords::NONE,
        Kind::Wall,
        Zone::Graveyard,
    );
    remove(
        "Capashen Unicorn",
        [1, 0, 0, 0, 0, 1],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Either,
        Zone::Graveyard,
    );
    remove(
        "Caustic Caterpillar",
        [0, 0, 0, 0, 1, 1],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Either,
        Zone::Graveyard,
    );
    remove(
        "Chandler",
        [0, 0, 0, 3, 0, 0],
        Cost::Tap,
        Keywords::NONE,
        Kind::ArtifactCreature,
        Zone::Graveyard,
    );
    remove(
        "Coastal Drake",
        [0, 1, 0, 0, 0, 1],
        Cost::Tap,
        Keywords::FLYING,
        Kind::Kavu,
        Zone::Hand,
    );
    remove(
        "Devout Witness",
        [1, 0, 0, 0, 0, 1],
        Cost::TapDiscard,
        Keywords::NONE,
        Kind::Either,
        Zone::Graveyard,
    );
    remove(
        "Druid Lyrist",
        [0, 0, 0, 0, 1, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Graveyard,
    );
    remove(
        "Elf Replica",
        [0, 0, 0, 0, 1, 1],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Graveyard,
    );
    remove(
        "Elvish Lyrist",
        [0, 0, 0, 0, 1, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Graveyard,
    );
    remove(
        "Elvish Skysweeper",
        [0, 0, 0, 0, 1, 4],
        Cost::Offer,
        Keywords::NONE,
        Kind::Flying,
        Zone::Graveyard,
    );
    remove(
        "Goblin Digging Team",
        [0, 0, 0, 0, 0, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Wall,
        Zone::Graveyard,
    );
    remove(
        "Goblin Replica",
        [0, 0, 0, 1, 0, 3],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Grotag Siege-Runner",
        [0, 0, 0, 1, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Defender,
        Zone::Graveyard,
    );
    remove(
        "Haazda Exonerator",
        [0, 0, 0, 0, 0, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Aura,
        Zone::Graveyard,
    );
    remove(
        "Joven",
        [0, 0, 0, 3, 0, 0],
        Cost::Tap,
        Keywords::NONE,
        Kind::NoncreatureArtifact,
        Zone::Graveyard,
    );
    remove(
        "Kami of Twisted Reflection",
        [0, 0, 0, 0, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Friendly,
        Zone::Hand,
    );
    remove(
        "Lawbringer",
        [0, 0, 0, 0, 0, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Red,
        Zone::Exile,
    );
    remove(
        "Lightbringer",
        [0, 0, 0, 0, 0, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Black,
        Zone::Exile,
    );
    remove(
        "Mine Bearer",
        [0, 0, 0, 0, 0, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Attacker,
        Zone::Graveyard,
    );
    remove(
        "Neurok Replica",
        [0, 1, 0, 0, 0, 1],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Creature,
        Zone::Hand,
    );
    remove(
        "Priest of Iroas",
        [1, 0, 0, 0, 0, 3],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Graveyard,
    );
    remove(
        "Quagmire Druid",
        [0, 0, 0, 0, 1, 0],
        Cost::TapOffer,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Graveyard,
    );
    remove(
        "Rats of Rath",
        [0, 0, 1, 0, 0, 0],
        Cost::Mana,
        Keywords::NONE,
        Kind::FriendlyKinds,
        Zone::Graveyard,
    );
    remove(
        "Reckless Reveler",
        [0, 0, 0, 1, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Ruinous Gremlin",
        [0, 0, 0, 1, 0, 2],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Scavenger Folk",
        [0, 0, 0, 0, 1, 0],
        Cost::TapSacrifice,
        Keywords::NONE,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Silverchase Fox",
        [1, 0, 0, 0, 0, 1],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Enchantment,
        Zone::Exile,
    );
    remove(
        "Sylvok Replica",
        [0, 0, 0, 0, 1, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Either,
        Zone::Graveyard,
    );
    remove(
        "Tolarian Sentinel",
        [0, 1, 0, 0, 0, 0],
        Cost::TapDiscard,
        Keywords::FLYING,
        Kind::FriendlyPermanent,
        Zone::Hand,
    );
    remove(
        "Torch Fiend",
        [0, 0, 0, 1, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Uktabi Faerie",
        [0, 0, 0, 0, 1, 3],
        Cost::Sacrifice,
        Keywords::FLYING,
        Kind::Artifact,
        Zone::Graveyard,
    );
    remove(
        "Waterfront Bouncer",
        [0, 1, 0, 0, 0, 0],
        Cost::TapDiscard,
        Keywords::NONE,
        Kind::Creature,
        Zone::Hand,
    );
    remove(
        "Westfold Rider",
        [0, 0, 0, 0, 0, 0],
        Cost::Sacrifice,
        Keywords::NONE,
        Kind::Either,
        Zone::Graveyard,
    );
}

#[test]
fn graveyard_abilities_observe_ownership_card_type_and_zone() {
    recover(
        "Corpse Hauler",
        [0, 0, 1, 0, 0, 2],
        Cost::Sacrifice,
        "Bear Cub",
        "Plains",
    );
    recover(
        "Crypt Creeper",
        [0, 0, 0, 0, 0, 0],
        Cost::Sacrifice,
        "Opt",
        "Bear Cub",
    );
    recover(
        "Groundskeeper",
        [0, 0, 0, 0, 1, 1],
        Cost::Mana,
        "Forest",
        "Jetmir's Garden",
    );
    recover(
        "Hana Kami",
        [0, 0, 0, 0, 1, 1],
        Cost::Sacrifice,
        "Waking Nightmare",
        "Opt",
    );
    recover(
        "Salvage Scout",
        [1, 0, 0, 0, 0, 0],
        Cost::Sacrifice,
        "Copper Myr",
        "Bear Cub",
    );
    recover(
        "Scribe of the Mindful",
        [0, 0, 0, 0, 0, 1],
        Cost::TapSacrifice,
        "Opt",
        "Forest",
    );
    recover(
        "Undertaker",
        [0, 0, 1, 0, 0, 0],
        Cost::TapDiscard,
        "Bear Cub",
        "Forest",
    );
}

#[test]
fn macabre_discards_for_zero_one_or_two_distinct_cards_across_graveyards() {
    let mut g = scenario(P);
    let faerie = put(&mut g, P, "Faerie Macabre", Zone::Hand);
    let friend = put(&mut g, P, "Forest", Zone::Graveyard);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let live = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    exact_cost(&mut g, [0; 6], activate(faerie, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(live),
        },
    );
    for count in 0..=2 {
        let mut child = g.clone();
        choose_targets(
            &mut child,
            &[Target::Card(friend), Target::Card(foe)][..count],
        );
        finish(&mut child);
        assert_eq!(child.object_view(faerie).zone, Zone::Graveyard);
        settle(&mut child);
        for (j, card) in [friend, foe].into_iter().enumerate() {
            assert_eq!(
                child.object_view(card).zone,
                if j < count {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn cryptkeeper_sacrifices_to_exile_one_graveyard() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Tormod's Cryptkeeper", Zone::Battlefield);
        let chosen = put(&mut g, owner, "Opt", Zone::Graveyard);
        let safe = put(&mut g, owner.other(), "Bear Cub", Zone::Graveyard);
        assert!(g.keywords(source).contains(Keywords::VIGILANCE));
        exact_cost(&mut g, [0; 6], activate(source, 0));
        choose_targets(&mut g, &[Target::Player(owner)]);
        finish(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(
            g.object_view(source).zone,
            if owner == P {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.object_view(chosen).zone, Zone::Exile);
        assert_eq!(g.object_view(safe).zone, Zone::Graveyard);
    }
}
